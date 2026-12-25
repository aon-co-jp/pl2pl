//! SQL の CREATE TABLE と INSERT を、RKintone の取り込み用パッケージ(アプリの定義とレコード)にする。
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// コメントを除く(文字列の中は残す)。`backslash` は MySQL のように文字列の中の \ が次の文字を守る方言。
fn without_comments(src: &str, backslash: bool) -> String {
    let c: Vec<char> = src.chars().collect();
    let (mut out, mut i, mut quote) = (String::new(), 0, None::<char>);
    while i < c.len() {
        let ch = c[i];
        if let Some(q) = quote {
            out.push(ch);
            if backslash && ch == '\\' && q != '`' && i + 1 < c.len() {
                out.push(c[i + 1]);
                i += 2;
                continue;
            }
            if ch == q {
                quote = None;
            }
        } else if (ch == '-' && c.get(i + 1) == Some(&'-')) || ch == '#' {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
            continue;
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                i += 1;
            }
            i += 2;
            out.push(' ');
            continue;
        } else {
            if matches!(ch, '\'' | '"' | '`') {
                quote = Some(ch);
            }
            out.push(ch);
        }
        i += 1;
    }
    out
}

/// 開きかっこの直後から、対応する閉じかっこまでを、いちばん外のカンマで分ける。
fn parts(body: &str) -> Option<Vec<String>> {
    let (mut list, mut item, mut depth, mut quote) = (Vec::new(), String::new(), 0, None::<char>);
    for ch in body.chars() {
        if let Some(q) = quote {
            if ch == q {
                quote = None;
            }
        } else {
            match ch {
                '\'' | '"' | '`' => quote = Some(ch),
                '(' => depth += 1,
                ')' if depth == 0 => {
                    list.push(item.trim().to_string());
                    return Some(list);
                }
                ')' => depth -= 1,
                ',' if depth == 0 => {
                    list.push(std::mem::take(&mut item).trim().to_string());
                    continue;
                }
                _ => {}
            }
        }
        item.push(ch);
    }
    None
}

/// RKintone の項目コード(文字・数字・_、64 バイトまで、数字で始めない、重ならない)にする。
fn code(name: &str, used: &mut BTreeSet<String>) -> String {
    let mut base: String = name
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if base.is_empty() || base.starts_with(char::is_numeric) {
        base.insert(0, 'f');
    }
    while base.len() > 60 {
        base.pop();
    }
    let mut out = base.clone();
    let mut n = 2;
    while !used.insert(out.clone()) {
        out = format!("{base}_{n}");
        n += 1;
    }
    out
}

/// INSERT の 1 つの値。`None` は読めない式。
type Literal = Option<String>;

/// `VALUES` の後ろの `(...),(...)` を読む。戻り値は (行, 読んだバイト数)。
fn tuples(text: &str, backslash: bool) -> (Vec<Vec<Literal>>, usize) {
    let mut rows = Vec::new();
    let mut c = text.char_indices().peekable();
    let mut end = 0;
    macro_rules! skip_space {
        () => {
            while c.next_if(|(_, ch)| ch.is_whitespace()).is_some() {}
        };
    }
    loop {
        skip_space!();
        if c.next_if(|&(_, ch)| ch == '(').is_none() {
            break;
        }
        let mut row = Vec::new();
        loop {
            skip_space!();
            c.next_if(|&(i, ch)| ch == 'N' && text[i + 1..].starts_with('\''));
            let quote = c
                .next_if(|&(_, ch)| ch == '\'' || (backslash && ch == '"'))
                .map(|(_, q)| q);
            let value = if let Some(q) = quote {
                let mut s = String::new();
                loop {
                    let Some((_, ch)) = c.next() else {
                        return (rows, end);
                    };
                    if backslash && ch == '\\' {
                        let Some((_, next)) = c.next() else {
                            return (rows, end);
                        };
                        s.push(match next {
                            'n' => '\n',
                            't' => '\t',
                            'r' => '\r',
                            other => other,
                        });
                    } else if ch != q {
                        s.push(ch);
                    } else if c.next_if(|&(_, n)| n == q).is_some() {
                        s.push(q);
                    } else {
                        break;
                    }
                }
                skip_space!();
                // 後ろに型の指定などが付く式は読まない
                let mut extra = false;
                while c.next_if(|&(_, ch)| ch != ',' && ch != ')').is_some() {
                    extra = true;
                }
                (!extra).then_some(s)
            } else {
                let (mut raw, mut depth, mut inside) = (String::new(), 0, false);
                while let Some(&(_, ch)) = c.peek() {
                    if !inside && depth == 0 && (ch == ',' || ch == ')') {
                        break;
                    }
                    match ch {
                        '\'' => inside = !inside,
                        '(' if !inside => depth += 1,
                        ')' if !inside => depth -= 1,
                        _ => {}
                    }
                    raw.push(ch);
                    c.next();
                }
                let raw = raw.trim();
                match raw.to_ascii_lowercase().as_str() {
                    "null" | "default" => Some(String::new()),
                    "true" => Some("1".into()),
                    "false" => Some("0".into()),
                    _ => raw
                        .parse::<f64>()
                        .ok()
                        .filter(|n| n.is_finite())
                        .map(|_| raw.to_string()),
                }
            };
            row.push(value);
            match c.next() {
                Some((_, ',')) => continue,
                Some((i, ')')) => {
                    end = i + 1;
                    break;
                }
                _ => return (rows, end),
            }
        }
        rows.push(row);
        skip_space!();
        if c.next_if(|&(_, ch)| ch == ',').is_none() {
            break;
        }
    }
    (rows, end)
}

fn is_date(s: &str) -> bool {
    let p: Vec<&str> = s.split('-').collect();
    if p.len() != 3
        || [p[0].len(), p[1].len(), p[2].len()] != [4, 2, 2]
        || !p.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit()))
    {
        return false;
    }
    let n: Vec<u32> = p.iter().map(|x| x.parse().unwrap_or(0)).collect();
    let leap = n[0].is_multiple_of(4) && (!n[0].is_multiple_of(100) || n[0].is_multiple_of(400));
    let days = match n[1] {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => 28 + u32::from(leap),
        _ => 0,
    };
    (1..=days).contains(&n[2])
}

/// RKintone が受け付ける値か(受け付けない値が 1 つでもあると、取り込み全体が失敗するため)。
fn fits(field: &Value, v: &str) -> bool {
    match field["type"].as_str() {
        Some("number") => v.parse::<f64>().is_ok_and(f64::is_finite),
        Some("date") => is_date(v),
        Some("choice") => field["options"]
            .as_array()
            .is_some_and(|o| o.iter().any(|x| x == v)),
        _ => v.len() <= 16 * 1024,
    }
}

/// INSERT の行を、表のアプリのレコードにする。
fn records(file: &str, text: &str, backslash: bool, apps: &mut [Value], notes: &mut Vec<String>) {
    let insert = Regex::new(r#"(?i)\b(?:insert|replace)\s+(?:ignore\s+)?into\s+((?:[`"\[]?[\p{L}\p{N}_$]+[`"\]]?\.)*[`"\[]?[\p{L}\p{N}_$ ]+?[`"\]]?)\s*(?:\(([^)]*)\))?\s*values\b"#).expect("fixed pattern");
    let bare = |s: &str| {
        s.rsplit('.')
            .next()
            .unwrap_or_default()
            .trim_matches(['`', '"', '[', ']', ' '])
            .to_string()
    };
    let mut at = 0;
    let mut counts: std::collections::BTreeMap<String, [usize; 3]> = Default::default();
    while let Some(c) = insert.captures_at(text, at) {
        let whole = c.get(0).expect("match");
        let table = bare(&c[1]);
        let (rows, used) = tuples(&text[whole.end()..], backslash);
        at = whole.end() + used;
        let Some(app) = apps.iter_mut().find(|a| {
            a["name"]
                .as_str()
                .is_some_and(|n| n.eq_ignore_ascii_case(&table))
        }) else {
            notes.push(format!("{file}: `{table}` の CREATE TABLE が無いので、データを飛ばします / data without a table definition skipped"));
            continue;
        };
        let fields = app["fields"].as_array().cloned().unwrap_or_default();
        let columns: Vec<Option<&Value>> = match c.get(2) {
            Some(list) => list
                .as_str()
                .split(',')
                .map(|n| {
                    fields.iter().find(|f| {
                        f["label"]
                            .as_str()
                            .is_some_and(|l| l.eq_ignore_ascii_case(&bare(n.trim())))
                    })
                })
                .collect(),
            None => fields.iter().map(Some).collect(),
        };
        let count = counts.entry(table.clone()).or_default();
        'rows: for row in rows {
            if row.len() != columns.len() || columns.iter().any(Option::is_none) {
                count[1] += 1;
                continue;
            }
            let mut values = serde_json::Map::new();
            let mut blanked = 0;
            for (value, field) in row.into_iter().zip(columns.iter().flatten()) {
                match value {
                    Some(v) if v.is_empty() => {}
                    Some(v) if fits(field, &v) => {
                        values.insert(
                            field["code"].as_str().unwrap_or_default().to_string(),
                            v.into(),
                        );
                    }
                    _ => blanked += 1,
                }
            }
            for f in fields.iter().filter(|f| f["required"] == true) {
                if !values.contains_key(f["code"].as_str().unwrap_or_default()) {
                    count[1] += 1;
                    continue 'rows;
                }
            }
            count[2] += blanked;
            count[0] += 1;
            if let Some(list) = app.as_object_mut().and_then(|a| {
                a.entry("records")
                    .or_insert_with(|| json!([]))
                    .as_array_mut()
            }) {
                list.push(values.into());
            }
        }
    }
    for (table, [moved, skipped, blanked]) in counts {
        notes.push(format!("{file}: `{table}` のレコード {moved} 件、飛ばした行 {skipped}、空にした値 {blanked} / records moved {moved}, rows skipped {skipped}, values blanked {blanked}"));
    }
}

/// 戻り値は (パッケージの JSON, 説明の行)。表が無ければ None。
pub fn convert(files: &[(String, String)]) -> Option<(String, Vec<String>)> {
    let re = |p: &str| Regex::new(p).expect("fixed pattern");
    let table = re(
        r#"(?i)\bcreate\s+(?:or\s+replace\s+)?(?:temporary\s+|global\s+temporary\s+)?table\s+(?:if\s+not\s+exists\s+)?((?:[`"\[]?[\p{L}\p{N}_$]+[`"\]]?\.)*[`"\[]?[\p{L}\p{N}_$ ]+?[`"\]]?)\s*\("#,
    );
    let column = re(
        r#"(?s)^(?:`([^`]+)`|"([^"]+)"|\[([^\]]+)\]|([\p{L}_][\p{L}\p{N}_$]*))\s+([A-Za-z][A-Za-z0-9_ ]*?)\s*(\(.*)?$"#,
    );
    let constraint = re(
        r"(?i)^(primary\s+key|foreign\s+key|unique(\s+(key|index))?\s*[\(`]|key\s|index\s|constraint\s|check\s*\(|fulltext\s|spatial\s|exclude\s)",
    );
    let choice = re(r"'((?:[^']|'')*)'");
    let (mut apps, mut notes) = (Vec::new(), Vec::new());
    for (file, source) in files {
        let text = without_comments(source, source.contains('`'));
        for found in table.captures_iter(&text) {
            let whole = found.get(0).expect("match");
            let name = found[1]
                .rsplit('.')
                .next()
                .unwrap_or_default()
                .trim_matches(['`', '"', '[', ']', ' '])
                .to_string();
            let Some(items) = parts(&text[whole.end()..]) else {
                notes.push(format!(
                    "{file}: `{name}` の定義が閉じていないので飛ばします / unterminated definition"
                ));
                continue;
            };
            let (mut fields, mut used) = (Vec::new(), BTreeSet::new());
            for item in items
                .iter()
                .filter(|i| !i.is_empty() && !constraint.is_match(i))
            {
                let Some(c) = column.captures(item) else {
                    notes.push(format!(
                        "{file}: `{name}` の列を読めません / unread column: {}",
                        item.chars().take(60).collect::<String>()
                    ));
                    continue;
                };
                let label = (1..=4)
                    .find_map(|i| c.get(i))
                    .map(|m| m.as_str().to_string())
                    .unwrap_or_default();
                let kind = c[5]
                    .split_whitespace()
                    .next()
                    .unwrap_or_default()
                    .to_ascii_lowercase();
                let rest = item[c.get(5).expect("type").start()..].to_ascii_lowercase();
                let arguments = c.get(6).map_or("", |m| m.as_str());
                let mut options: Vec<String> = Vec::new();
                let field_type = match kind.as_str() {
                    "tinyint" | "smallint" | "mediumint" | "int" | "integer" | "bigint"
                    | "decimal" | "numeric" | "number" | "float" | "double" | "real" | "money"
                    | "serial" | "bigserial" | "int2" | "int4" | "int8" => "number",
                    "date" => "date",
                    "enum" => {
                        let end = arguments.find(')').unwrap_or(arguments.len());
                        for v in choice.captures_iter(&arguments[..end]) {
                            let v = v[1].replace("''", "'");
                            if !v.is_empty() && !options.contains(&v) {
                                options.push(v);
                            }
                        }
                        if options.is_empty() {
                            "text"
                        } else {
                            "choice"
                        }
                    }
                    "char" | "varchar" | "nvarchar" | "nchar" | "text" | "tinytext"
                    | "mediumtext" | "longtext" | "clob" | "varchar2" | "nvarchar2"
                    | "character" | "string" => "text",
                    _ => {
                        notes.push(format!("{file}: `{name}`.`{label}` の型 {kind} は文字にします / stored as text"));
                        "text"
                    }
                };
                // 自動で入る列は、必須にすると登録できなくなる
                let filled = [
                    "default",
                    "auto_increment",
                    "autoincrement",
                    "identity",
                    "serial",
                    "generated",
                ]
                .iter()
                .any(|w| rest.contains(w));
                let required = rest.contains("not null") && !filled;
                let field = code(&label, &mut used);
                fields.push(json!({ "code": field, "label": label, "type": field_type, "required": required, "options": options }));
            }
            if fields.is_empty() || fields.len() > 200 {
                notes.push(format!("{file}: `{name}` は項目が 0 か 200 を超えるので飛ばします / skipped (0 or more than 200 columns)"));
                continue;
            }
            notes.push(format!(
                "{file}: `{name}` → アプリ({} 項目)/ app with {} fields",
                fields.len(),
                fields.len()
            ));
            apps.push(json!({ "name": name, "fields": fields }));
        }
    }
    if apps.is_empty() {
        return None;
    }
    for (file, source) in files {
        let backslash = source.contains('`');
        records(
            file,
            &without_comments(source, backslash),
            backslash,
            &mut apps,
            &mut notes,
        );
    }
    let body: Value = json!({ "package": { "format": "rkintone-package", "apps": apps } });
    let text = format!("{body}\n");
    if text.len() > 4 * 1024 * 1024 {
        notes.push("4 MiB を超えるので、RKintone に一度で取り込めません。SQL を分けてください / larger than RKintone's 4 MiB import limit; split the SQL".into());
    }
    Some((text, notes))
}

/// `convert` の出力(RKintone のパッケージ)から、kintone に渡す形のファイルを作る。
/// アプリごとに `<名前>.fields.json`(フィールド定義、`app/form/fields` に追加する本文)と
/// `<名前>.records.json`(`records` の配列、`{"コード":{"value":..}}`)を返す。
pub fn kintone_files(package: &str) -> Vec<(String, String)> {
    let Ok(body) = serde_json::from_str::<Value>(package) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for app in body["package"]["apps"].as_array().into_iter().flatten() {
        let name = app["name"].as_str().unwrap_or("app");
        let mut properties = serde_json::Map::new();
        for f in app["fields"].as_array().into_iter().flatten() {
            let code = f["code"].as_str().unwrap_or_default();
            let label = f["label"].as_str().unwrap_or(code);
            let required = f["required"].as_bool().unwrap_or(false);
            let options: Vec<&str> = f["options"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
                .collect();
            let field = match f["type"].as_str().unwrap_or("text") {
                "number" => {
                    json!({ "type": "NUMBER", "code": code, "label": label, "required": required })
                }
                "date" => {
                    json!({ "type": "DATE", "code": code, "label": label, "required": required })
                }
                "choice" => {
                    json!({ "type": "DROP_DOWN", "code": code, "label": label, "required": required, "options": options.iter().enumerate().map(|(i, o)| (o.to_string(), json!({ "label": o, "index": i.to_string() }))).collect::<serde_json::Map<_, _>>() })
                }
                _ => {
                    json!({ "type": "SINGLE_LINE_TEXT", "code": code, "label": label, "required": required })
                }
            };
            properties.insert(code.to_string(), field);
        }
        let rows: Vec<Value> = app["records"]
            .as_array()
            .into_iter()
            .flatten()
            .map(|r| {
                Value::Object(
                    r.as_object()
                        .into_iter()
                        .flatten()
                        .map(|(k, v)| (k.clone(), json!({ "value": v })))
                        .collect(),
                )
            })
            .collect();
        out.push((
            format!("{name}.fields.json"),
            format!(
                "{}
",
                json!({ "properties": properties })
            ),
        ));
        out.push((
            format!("{name}.records.json"),
            format!(
                "{}
",
                json!({ "records": rows })
            ),
        ));
    }
    out
}

/// RKintone のアプリ(`rkintone.Data/Export` の JSON、またはその `package`、アプリ 1 つ)→ kintone に渡す形のファイル。
/// 写真・動画の項目は移さず、自動計算の項目は文字として移す(値だけ)。戻り値は (ファイル, 説明の行)。アプリが無ければ None。
pub fn rkintone_to_kintone(
    sources: &[(String, String)],
) -> Option<(Vec<(String, String)>, Vec<String>)> {
    let (mut apps, mut notes) = (Vec::new(), Vec::new());
    for (file, source) in sources {
        let Ok(root) = serde_json::from_str::<Value>(source.trim_start_matches('\u{feff}')) else {
            notes.push(format!("{file}: JSON として読めません / not valid JSON"));
            continue;
        };
        let package = root.get("package").unwrap_or(&root);
        let list: Vec<Value> = match package.get("apps").and_then(Value::as_array) {
            Some(l) => l.clone(),
            None if package.get("fields").is_some() => vec![package.clone()],
            None => continue,
        };
        for mut app in list {
            let name = app["name"].as_str().unwrap_or("app").to_string();
            if let Some(fields) = app["fields"].as_array_mut() {
                fields.retain(|f| {
                    let skip = matches!(f["type"].as_str(), Some("photo" | "video"));
                    if skip {
                        notes.push(format!("{file}: `{name}`.`{}` は kintone に移しません / skipped (photo and video)", f["code"].as_str().unwrap_or_default()));
                    }
                    !skip
                });
                for f in fields.iter().filter(|f| f["type"] == "calc") {
                    notes.push(format!("{file}: `{name}`.`{}`(calc)は値だけ文字で移します / moved as text (value only)", f["code"].as_str().unwrap_or_default()));
                }
            }
            apps.push(app);
        }
    }
    if apps.is_empty() {
        return None;
    }
    Some((
        kintone_files(&json!({ "package": { "apps": apps } }).to_string()),
        notes,
    ))
}

/// kintone のフィールド定義(`app/form/fields` の応答)と、あればレコードの JSON から、RKintone のアプリ 1 つ分を作る。
/// 移せない種類(添付ファイル・サブテーブル・システムの項目・ラベルなど)は飛ばして `notes` に書く。
fn kintone_app(
    file: &str,
    definition: &Value,
    records: Option<&Value>,
    notes: &mut Vec<String>,
) -> Value {
    let stem = std::path::Path::new(file)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("app");
    let mut properties: Vec<&Value> = definition["properties"]
        .as_object()
        .into_iter()
        .flat_map(|p| p.values())
        .collect();
    properties.sort_by_key(|f| f["code"].as_str().unwrap_or_default().to_string());
    let (mut fields, mut kept) = (Vec::new(), Vec::new());
    for f in properties {
        let (code, kind) = (
            f["code"].as_str().unwrap_or_default(),
            f["type"].as_str().unwrap_or_default(),
        );
        let mapped = match kind {
            "SINGLE_LINE_TEXT"
            | "MULTI_LINE_TEXT"
            | "RICH_TEXT"
            | "LINK"
            | "TIME"
            | "DATETIME"
            | "CHECK_BOX"
            | "MULTI_SELECT"
            | "USER_SELECT"
            | "ORGANIZATION_SELECT"
            | "GROUP_SELECT" => "text",
            "NUMBER" => "number",
            "CALC"
                if f["format"]
                    .as_str()
                    .is_some_and(|x| x.starts_with("NUMBER")) =>
            {
                "number"
            }
            "CALC" => "text",
            "DATE" => "date",
            "DROP_DOWN" | "RADIO_BUTTON" => "choice",
            _ => {
                notes.push(format!(
                    "{file}: `{code}`({kind})は SQL に移しません / skipped ({kind})"
                ));
                continue;
            }
        };
        let mut options: Vec<(u64, String)> = f["options"]
            .as_object()
            .into_iter()
            .flat_map(|o| o.iter())
            .map(|(k, v)| {
                (
                    v["index"]
                        .as_str()
                        .and_then(|i| i.parse().ok())
                        .unwrap_or(0),
                    k.clone(),
                )
            })
            .collect();
        options.sort();
        let options: Vec<String> = options.into_iter().map(|o| o.1).collect();
        fields.push(json!({ "code": code, "label": f["label"].as_str().unwrap_or(code), "type": if mapped == "choice" && options.is_empty() { "text" } else { mapped }, "required": f["required"].as_bool().unwrap_or(false), "options": options }));
        kept.push(code.to_string());
    }
    let flat = |v: &Value| -> String {
        match v {
            Value::String(s) => s.clone(),
            Value::Array(list) => list
                .iter()
                .map(|x| {
                    x.get("code")
                        .and_then(Value::as_str)
                        .or_else(|| x.as_str())
                        .unwrap_or_default()
                        .to_string()
                })
                .collect::<Vec<_>>()
                .join(","),
            Value::Number(n) => n.to_string(),
            _ => String::new(),
        }
    };
    let rows: Vec<Value> = records
        .and_then(|r| r["records"].as_array())
        .into_iter()
        .flatten()
        .map(|r| {
            Value::Object(
                kept.iter()
                    .filter_map(|code| {
                        r.get(code)
                            .map(|c| (code.clone(), Value::String(flat(&c["value"]))))
                    })
                    .collect(),
            )
        })
        .collect();
    json!({ "name": stem, "fields": fields, "records": rows })
}

fn is_kintone_definition(v: &Value) -> bool {
    v.get("properties")
        .and_then(Value::as_object)
        .is_some_and(|p| {
            !p.is_empty()
                && p.values()
                    .all(|f| f["type"].is_string() && f["code"].is_string())
        })
}

/// RKintone のアプリ(`rkintone.Data/Export` の応答、またはその `package`、アプリ 1 つ)や、
/// kintone のフィールド定義(あればレコードの JSON も)→ SQL。
/// `mysql` は選択肢を ENUM にし、`portable` は TEXT にする。戻り値は (SQL, 説明の行)。アプリが無ければ None。
pub fn export_sql(sources: &[(String, String)], dialect: &str) -> Option<(String, Vec<String>)> {
    let mysql = dialect != "portable";
    let quote = |name: &str| {
        if mysql {
            format!("`{}`", name.replace('`', "``"))
        } else {
            format!("\"{}\"", name.replace('"', "\"\""))
        }
    };
    let text = |v: &str| {
        let v = v.replace('\'', "''");
        format!("'{}'", if mysql { v.replace('\\', "\\\\") } else { v })
    };
    let (mut out, mut notes) = (String::new(), Vec::new());
    let mut names = BTreeSet::new();
    let mut parsed: Vec<(&String, Value)> = Vec::new();
    for (file, source) in sources {
        match serde_json::from_str::<Value>(source.trim_start_matches('\u{feff}')) {
            Ok(v) => parsed.push((file, v)),
            Err(_) => notes.push(format!("{file}: JSON として読めません / not valid JSON")),
        }
    }
    // kintone のレコードは、定義が 1 つだけのときに、その定義に付ける
    let definitions = parsed
        .iter()
        .filter(|(_, v)| is_kintone_definition(v))
        .count();
    let kintone_records = parsed.iter().find(|(_, v)| {
        v["records"].as_array().is_some_and(|a| {
            !a.is_empty()
                && a.iter().all(|r| {
                    r.is_object()
                        && r.as_object()
                            .is_some_and(|o| o.values().all(|c| c.get("value").is_some()))
                })
        })
    });
    let mut found: Vec<(&String, Value)> = Vec::new();
    for (file, root) in &parsed {
        if is_kintone_definition(root) {
            let records = kintone_records.filter(|_| definitions == 1).map(|(_, v)| v);
            found.push((file, kintone_app(file, root, records, &mut notes)));
            continue;
        }
        let package = root.get("package").unwrap_or(root);
        match package.get("apps").and_then(Value::as_array) {
            Some(list) => found.extend(list.iter().map(|a| (*file, a.clone()))),
            None if package.get("fields").is_some() => found.push((file, package.clone())),
            None => {}
        }
    }
    {
        for (file, app) in found.iter().map(|(f, a)| (*f, a)) {
            let name = app["name"].as_str().unwrap_or("app");
            let table = code(name, &mut names);
            let mut columns: Vec<(&str, &str, bool, Vec<&str>)> = Vec::new();
            for f in app["fields"].as_array().into_iter().flatten() {
                let (code, kind) = (
                    f["code"].as_str().unwrap_or_default(),
                    f["type"].as_str().unwrap_or("text"),
                );
                if code.is_empty() {
                    continue;
                }
                if matches!(kind, "photo" | "video" | "calc") {
                    notes.push(format!("{file}: `{name}`.`{code}`({kind})は SQL に移しません / skipped ({kind} fields are not moved)"));
                    continue;
                }
                let options = f["options"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                    .collect();
                columns.push((
                    code,
                    kind,
                    f["required"].as_bool().unwrap_or(false),
                    options,
                ));
            }
            if columns.is_empty() {
                notes.push(format!("{file}: `{name}` は移せる項目が無いので飛ばします / skipped (no movable fields)"));
                continue;
            }
            let defs: Vec<String> = columns
                .iter()
                .map(|(code, kind, required, options)| {
                    let ty = match *kind {
                        "number" => "DOUBLE".to_string(),
                        "date" => "DATE".to_string(),
                        "choice" if mysql && !options.is_empty() => format!(
                            "ENUM({})",
                            options
                                .iter()
                                .map(|o| text(o))
                                .collect::<Vec<_>>()
                                .join(", ")
                        ),
                        _ => "TEXT".to_string(),
                    };
                    format!(
                        "  {} {}{}",
                        quote(code),
                        ty,
                        if *required { " NOT NULL" } else { "" }
                    )
                })
                .collect();
            out.push_str(&format!(
                "CREATE TABLE {} (\n{}\n);\n",
                quote(&table),
                defs.join(",\n")
            ));
            let (mut rows, mut blanked) = (Vec::new(), 0usize);
            for r in app["records"].as_array().into_iter().flatten() {
                let values: Vec<String> = columns
                    .iter()
                    .map(|(code, kind, _, _)| {
                        let v = r[*code].as_str().unwrap_or_default();
                        if v.is_empty() {
                            return "NULL".to_string();
                        }
                        match *kind {
                            "number" => match v.parse::<f64>() {
                                Ok(n) if n.is_finite() => n.to_string(),
                                _ => {
                                    blanked += 1;
                                    "NULL".to_string()
                                }
                            },
                            "date" if is_date(v) => text(v),
                            "date" => {
                                blanked += 1;
                                "NULL".to_string()
                            }
                            _ => text(v),
                        }
                    })
                    .collect();
                rows.push(format!("({})", values.join(", ")));
            }
            let header = format!(
                "INSERT INTO {} ({}) VALUES\n",
                quote(&table),
                columns
                    .iter()
                    .map(|c| quote(c.0))
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            for chunk in rows.chunks(50) {
                out.push_str(&format!("{header}{};\n", chunk.join(",\n")));
            }
            out.push('\n');
            notes.push(format!("{file}: `{name}` → テーブル `{table}`({} 列・{} 行、空にした値 {blanked})/ table with {} columns and {} rows, values blanked {blanked}", columns.len(), rows.len(), columns.len(), rows.len()));
        }
    }
    (!out.is_empty()).then_some((out, notes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_become_records() {
        let sql = "CREATE TABLE `t` (id INT, name VARCHAR(20) NOT NULL, d DATE, s ENUM('a','b'));\nINSERT INTO `t` VALUES (1,'it\\'s; -- not a comment','2028-02-29','a'),(2,'x''y','2026-02-29','z'),(3,NULL,NULL,'b');\ninsert into t (name, id) values ('(1,2)', -4.5), (upper('q'), 5);\nINSERT INTO other VALUES (1);\n";
        let (body, notes) = convert(&[("a.sql".into(), sql.into())]).unwrap();
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(
            v["package"]["apps"][0]["records"],
            json!([{ "id": "1", "name": "it's; -- not a comment", "d": "2028-02-29", "s": "a" }, { "id": "2", "name": "x'y" }, { "id": "-4.5", "name": "(1,2)" }])
        );
        assert!(
            notes
                .iter()
                .any(|n| n.contains("records moved 3, rows skipped 2, values blanked 2")),
            "{notes:?}"
        );
        assert!(notes.iter().any(|n| n.contains("`other`")));
    }

    #[test]
    fn rkintone_apps_become_sql_and_round_trip() {
        let sql = "CREATE TABLE items (\n  name VARCHAR(80) NOT NULL,\n  price DECIMAL(10,2),\n  state ENUM('on','it''s'),\n  bought DATE\n);\nINSERT INTO items VALUES ('a\\\\b', 1.5, 'on', '2026-12-01'),('it''s; x', NULL, 'it''s', NULL);\n";
        let (first, _) = convert(&[("a.sql".into(), sql.into())]).unwrap();
        let (back, notes) = export_sql(&[("p.json".into(), first.clone())], "mysql").unwrap();
        assert!(
            back.contains("CREATE TABLE `items`") && back.contains("ENUM('on', 'it''s')"),
            "{back}"
        );
        let (second, _) = convert(&[("b.sql".into(), back)]).unwrap();
        assert_eq!(
            serde_json::from_str::<Value>(&first).unwrap(),
            serde_json::from_str::<Value>(&second).unwrap(),
            "{notes:?}"
        );
        let (portable, _) = export_sql(&[("p.json".into(), first)], "portable").unwrap();
        assert!(
            portable.contains("\"state\" TEXT") && !portable.contains("ENUM"),
            "{portable}"
        );
        assert!(export_sql(&[("x.json".into(), "{}".into())], "mysql").is_none());
    }

    #[test]
    fn sql_becomes_kintone_files_and_back() {
        let sql = "CREATE TABLE c (id INT NOT NULL, rank ENUM('a','b'), since DATE);
INSERT INTO c (id,rank,since) VALUES (1,'a','2026-01-02');";
        let (package, _) = convert(&[("a.sql".into(), sql.into())]).expect("package");
        let files = kintone_files(&package);
        assert_eq!(files.len(), 2);
        let fields: Value = serde_json::from_str(&files[0].1).unwrap();
        assert_eq!(fields["properties"]["rank"]["type"], "DROP_DOWN");
        assert_eq!(fields["properties"]["rank"]["options"]["b"]["index"], "1");
        assert_eq!(fields["properties"]["id"]["type"], "NUMBER");
        let records: Value = serde_json::from_str(&files[1].1).unwrap();
        assert_eq!(records["records"][0]["rank"]["value"], "a");
        let back = export_sql(
            &[
                ("c.fields.json".into(), files[0].1.clone()),
                ("c.records.json".into(), files[1].1.clone()),
            ],
            "portable",
        )
        .expect("sql");
        assert!(back.0.contains("'2026-01-02'"));
    }

    #[test]
    fn rkintone_apps_become_kintone_files() {
        let app = r#"{"package":{"apps":[{"name":"t","fields":[{"code":"a","label":"A","type":"text","required":true,"options":[]},{"code":"p","label":"P","type":"photo","required":false,"options":[]}],"records":[{"a":"x"}]}]}}"#;
        let (files, notes) = rkintone_to_kintone(&[("e.json".into(), app.into())]).expect("files");
        let fields: Value = serde_json::from_str(&files[0].1).unwrap();
        assert!(fields["properties"]["p"].is_null());
        assert_eq!(fields["properties"]["a"]["required"], true);
        assert!(notes.iter().any(|n| n.contains("photo")));
    }

    #[test]
    fn kintone_definitions_become_sql() {
        let fields = r#"{"properties":{"件名":{"code":"件名","type":"SINGLE_LINE_TEXT","required":true},"ランク":{"code":"ランク","type":"DROP_DOWN","options":{"B":{"label":"B","index":"1"},"A":{"label":"A","index":"0"}}},"数":{"code":"数","type":"NUMBER"},"日":{"code":"日","type":"DATE"},"添付":{"code":"添付","type":"FILE"},"タグ":{"code":"タグ","type":"CHECK_BOX","options":{}}}}"#;
        let records = r#"{"records":[{"件名":{"value":"a"},"ランク":{"value":"A"},"数":{"value":"3"},"日":{"value":"2026-01-02"},"タグ":{"value":["x","y"]}}]}"#;
        let (sql, notes) = export_sql(
            &[
                ("fields.json".into(), fields.into()),
                ("rec.json".into(), records.into()),
            ],
            "mysql",
        )
        .unwrap();
        assert!(
            sql.contains("`ランク` ENUM('A', 'B')")
                && sql.contains("`件名` TEXT NOT NULL")
                && sql.contains("('x,y', 'A', 'a', 3, '2026-01-02')"),
            "{sql}"
        );
        assert!(
            !sql.contains("添付") && notes.iter().any(|n| n.contains("FILE")),
            "{notes:?}"
        );
    }

    #[test]
    fn tables_become_apps() {
        let sql = "-- create table ignored (x int);\nCREATE TABLE IF NOT EXISTS `shop`.`items` (\n  id INT NOT NULL AUTO_INCREMENT,\n  `item name` VARCHAR(80) NOT NULL COMMENT 'a, (b)',\n  price DECIMAL(10,2) DEFAULT 0,\n  state ENUM('on','it''s') NOT NULL,\n  bought DATE,\n  at DATETIME,\n  PRIMARY KEY (id),\n  KEY k (price)\n) ENGINE=InnoDB;\n";
        let (body, notes) = convert(&[("a.sql".into(), sql.into())]).unwrap();
        let v: Value = serde_json::from_str(&body).unwrap();
        let app = &v["package"]["apps"][0];
        assert_eq!(app["name"], "items");
        let got: Vec<String> = app["fields"]
            .as_array()
            .unwrap()
            .iter()
            .map(|f| {
                format!(
                    "{} {} {}",
                    f["code"].as_str().unwrap(),
                    f["type"].as_str().unwrap(),
                    f["required"]
                )
            })
            .collect();
        assert_eq!(
            got,
            [
                "id number false",
                "item_name text true",
                "price number false",
                "state choice true",
                "bought date false",
                "at text false"
            ]
        );
        assert_eq!(app["fields"][3]["options"], json!(["on", "it's"]));
        assert_eq!(v["package"]["apps"].as_array().unwrap().len(), 1);
        assert!(notes.iter().any(|n| n.contains("datetime")));
        assert!(convert(&[("b.sql".into(), "select 1;".into())]).is_none());
    }
}
