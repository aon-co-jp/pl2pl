//! SQL の CREATE TABLE を、RKintone の取り込み用パッケージ(アプリの定義)にする。データは移さない。
use regex::Regex;
use serde_json::{json, Value};
use std::collections::BTreeSet;

/// コメントを除く(文字列の中は残す)。
fn without_comments(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let (mut out, mut i, mut quote) = (String::new(), 0, None::<char>);
    while i < c.len() {
        let ch = c[i];
        if let Some(q) = quote {
            out.push(ch);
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
    let mut base: String = name.chars().map(|c| if c.is_alphanumeric() || c == '_' { c } else { '_' }).collect();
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

/// 戻り値は (パッケージの JSON, 説明の行)。表が無ければ None。
pub fn convert(files: &[(String, String)]) -> Option<(String, Vec<String>)> {
    let re = |p: &str| Regex::new(p).expect("fixed pattern");
    let table = re(r#"(?i)\bcreate\s+(?:or\s+replace\s+)?(?:temporary\s+|global\s+temporary\s+)?table\s+(?:if\s+not\s+exists\s+)?((?:[`"\[]?[\p{L}\p{N}_$]+[`"\]]?\.)*[`"\[]?[\p{L}\p{N}_$ ]+?[`"\]]?)\s*\("#);
    let column = re(r#"(?s)^(?:`([^`]+)`|"([^"]+)"|\[([^\]]+)\]|([\p{L}_][\p{L}\p{N}_$]*))\s+([A-Za-z][A-Za-z0-9_ ]*?)\s*(\(.*)?$"#);
    let constraint = re(r"(?i)^(primary\s+key|foreign\s+key|unique(\s+(key|index))?\s*[\(`]|key\s|index\s|constraint\s|check\s*\(|fulltext\s|spatial\s|exclude\s)");
    let choice = re(r"'((?:[^']|'')*)'");
    let (mut apps, mut notes) = (Vec::new(), Vec::new());
    for (file, source) in files {
        let text = without_comments(source);
        for found in table.captures_iter(&text) {
            let whole = found.get(0).expect("match");
            let name = found[1].rsplit('.').next().unwrap_or_default().trim_matches(['`', '"', '[', ']', ' ']).to_string();
            let Some(items) = parts(&text[whole.end()..]) else {
                notes.push(format!("{file}: `{name}` の定義が閉じていないので飛ばします / unterminated definition"));
                continue;
            };
            let (mut fields, mut used) = (Vec::new(), BTreeSet::new());
            for item in items.iter().filter(|i| !i.is_empty() && !constraint.is_match(i)) {
                let Some(c) = column.captures(item) else {
                    notes.push(format!("{file}: `{name}` の列を読めません / unread column: {}", item.chars().take(60).collect::<String>()));
                    continue;
                };
                let label = (1..=4).find_map(|i| c.get(i)).map(|m| m.as_str().to_string()).unwrap_or_default();
                let kind = c[5].split_whitespace().next().unwrap_or_default().to_ascii_lowercase();
                let rest = item[c.get(5).expect("type").start()..].to_ascii_lowercase();
                let arguments = c.get(6).map_or("", |m| m.as_str());
                let mut options: Vec<String> = Vec::new();
                let field_type = match kind.as_str() {
                    "tinyint" | "smallint" | "mediumint" | "int" | "integer" | "bigint" | "decimal" | "numeric" | "number" | "float" | "double" | "real" | "money" | "serial" | "bigserial" | "int2" | "int4" | "int8" => "number",
                    "date" => "date",
                    "enum" => {
                        let end = arguments.find(')').unwrap_or(arguments.len());
                        for v in choice.captures_iter(&arguments[..end]) {
                            let v = v[1].replace("''", "'");
                            if !v.is_empty() && !options.contains(&v) {
                                options.push(v);
                            }
                        }
                        if options.is_empty() { "text" } else { "choice" }
                    }
                    "char" | "varchar" | "nvarchar" | "nchar" | "text" | "tinytext" | "mediumtext" | "longtext" | "clob" | "varchar2" | "nvarchar2" | "character" | "string" => "text",
                    _ => {
                        notes.push(format!("{file}: `{name}`.`{label}` の型 {kind} は文字にします / stored as text"));
                        "text"
                    }
                };
                // 自動で入る列は、必須にすると登録できなくなる
                let filled = ["default", "auto_increment", "autoincrement", "identity", "serial", "generated"].iter().any(|w| rest.contains(w));
                let required = rest.contains("not null") && !filled;
                let field = code(&label, &mut used);
                fields.push(json!({ "code": field, "label": label, "type": field_type, "required": required, "options": options }));
            }
            if fields.is_empty() || fields.len() > 200 {
                notes.push(format!("{file}: `{name}` は項目が 0 か 200 を超えるので飛ばします / skipped (0 or more than 200 columns)"));
                continue;
            }
            notes.push(format!("{file}: `{name}` → アプリ({} 項目)/ app with {} fields", fields.len(), fields.len()));
            apps.push(json!({ "name": name, "fields": fields }));
        }
    }
    if apps.is_empty() {
        return None;
    }
    let body: Value = json!({ "package": { "format": "rkintone-package", "apps": apps } });
    Some((format!("{body:#}\n"), notes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables_become_apps() {
        let sql = "-- create table ignored (x int);\nCREATE TABLE IF NOT EXISTS `shop`.`items` (\n  id INT NOT NULL AUTO_INCREMENT,\n  `item name` VARCHAR(80) NOT NULL COMMENT 'a, (b)',\n  price DECIMAL(10,2) DEFAULT 0,\n  state ENUM('on','it''s') NOT NULL,\n  bought DATE,\n  at DATETIME,\n  PRIMARY KEY (id),\n  KEY k (price)\n) ENGINE=InnoDB;\n";
        let (body, notes) = convert(&[("a.sql".into(), sql.into())]).unwrap();
        let v: Value = serde_json::from_str(&body).unwrap();
        let app = &v["package"]["apps"][0];
        assert_eq!(app["name"], "items");
        let got: Vec<String> = app["fields"].as_array().unwrap().iter().map(|f| format!("{} {} {}", f["code"].as_str().unwrap(), f["type"].as_str().unwrap(), f["required"])).collect();
        assert_eq!(got, ["id number false", "item_name text true", "price number false", "state choice true", "bought date false", "at text false"]);
        assert_eq!(app["fields"][3]["options"], json!(["on", "it's"]));
        assert_eq!(v["package"]["apps"].as_array().unwrap().len(), 1);
        assert!(notes.iter().any(|n| n.contains("datetime")));
        assert!(convert(&[("b.sql".into(), "select 1;".into())]).is_none());
    }
}
