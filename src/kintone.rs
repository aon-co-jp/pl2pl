//! kintone のカスタマイズ用 JavaScript / TypeScript の解析。kintone には VBA やマクロは無く、カスタマイズは JavaScript。
//! 使っているイベント・項目コード・API の呼び出しを一覧にし、RKintone のアプリ定義の下書きを作る。処理の中身は変換しない。
use regex::Regex;
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default)]
pub struct Found {
    /// 名前 → 使っている場所
    pub events: BTreeMap<String, BTreeSet<String>>,
    pub fields: BTreeMap<String, BTreeSet<String>>,
    pub apis: BTreeMap<String, BTreeSet<String>>,
    pub notes: Vec<String>,
}

/// `//` と `/* */` のコメントを空白にする(文字列の中は残す。行番号は変えない)。
fn without_comments(src: &str) -> String {
    let c: Vec<char> = src.chars().collect();
    let (mut out, mut i, mut quote) = (String::new(), 0, None::<char>);
    while i < c.len() {
        let ch = c[i];
        if let Some(q) = quote {
            out.push(ch);
            if ch == '\\' && i + 1 < c.len() {
                out.push(c[i + 1]);
                i += 2;
                continue;
            }
            if ch == q || (ch == '\n' && q != '`') {
                quote = None;
            }
            i += 1;
        } else if ch == '/' && c.get(i + 1) == Some(&'/') {
            while i < c.len() && c[i] != '\n' {
                i += 1;
            }
        } else if ch == '/' && c.get(i + 1) == Some(&'*') {
            i += 2;
            while i < c.len() && !(c[i] == '*' && c.get(i + 1) == Some(&'/')) {
                if c[i] == '\n' {
                    out.push('\n');
                }
                i += 1;
            }
            i += 2;
            out.push(' ');
        } else {
            if matches!(ch, '"' | '\'' | '`') {
                quote = Some(ch);
            }
            out.push(ch);
            i += 1;
        }
    }
    out
}

pub fn scan(file: &str, src: &str, found: &mut Found) {
    let text = without_comments(src);
    if !text.contains("kintone") {
        return;
    }
    let re = |p: &str| Regex::new(p).expect("fixed pattern");
    let line = |at: usize| format!("{file}:{}", text[..at].matches('\n').count() + 1);
    let add = |map: &mut BTreeMap<String, BTreeSet<String>>, name: &str, at: usize| {
        map.entry(name.to_string()).or_default().insert(line(at));
    };
    // イベント名の文字列(`app.record.…` / `mobile.app.record.…` / `portal.show` など)
    let event = re(
        r#"['"`]((?:mobile\.)?(?:app|portal|report|space\.portal)\.[a-zA-Z_][\w.]*(?:\.[^'"`\s]+)?)['"`]"#,
    );
    for c in event.captures_iter(&text) {
        let m = c.get(1).expect("group");
        add(&mut found.events, m.as_str(), m.start());
    }
    for m in re(r"kintone\.events\.on\(\s*([A-Za-z_$][\w$.]*)\s*,").captures_iter(&text) {
        let at = m.get(1).expect("group");
        found.notes.push(format!("{}: イベント名が変数 `{}` なので、中身を確かめてください / event names come from a variable", line(at.start()), at.as_str()));
    }
    let bracket = re(r#"\brecord\s*\[\s*['"]([^'"\]\n]+)['"]\s*\]\s*(?:\.|\[\s*['"])value"#);
    let dotted = re(r"\brecord\.([\p{L}_][\p{L}\p{N}_]*)\.value\b");
    for pattern in [&bracket, &dotted] {
        for c in pattern.captures_iter(&text) {
            let m = c.get(1).expect("group");
            if !m.as_str().starts_with('$') {
                add(&mut found.fields, m.as_str(), m.start());
            }
        }
    }
    for c in re(r#"['"`](/k/(?:guest/\d+/)?v1/[\w./-]+?)(?:\.json)?['"`?]"#).captures_iter(&text) {
        let m = c.get(1).expect("group");
        add(&mut found.apis, m.as_str(), m.start());
    }
    for (name, why) in [("kintone.proxy", "外部サービスの呼び出し / calls an outside service"), ("kintone.plugin", "プラグインの機能 / plug-in feature"), ("setFieldShown", "項目の表示切替(RKintone のフォームでは手で設定) / show or hide a field (set by hand in RKintone)"), ("setFieldDisabled", "項目の入力禁止(RKintone では読み取り専用の項目) / disable a field (a read-only field in RKintone)"), ("event.error", "入力検査のエラー(RKintone の必須・型の検査に当たるか確認) / validation error (compare with RKintone required and type checks)"), ("record[", "")] {
        if why.is_empty() {
            if re(r"\brecord\s*\[\s*[A-Za-z_$]").is_match(&text) {
                found.notes.push(format!("{file}: 項目コードを変数で指定している箇所は拾えません / field codes given by variables are not detected"));
            }
        } else if let Some(at) = text.find(name) {
            found.notes.push(format!("{}: `{name}` — {why}", line(at)));
        }
    }
}

fn places(set: &BTreeSet<String>) -> String {
    let shown: Vec<&str> = set.iter().take(5).map(String::as_str).collect();
    let more = if set.len() > 5 {
        format!(" +{}", set.len() - 5)
    } else {
        String::new()
    };
    format!("{}{more}", shown.join(", "))
}

fn json_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' | '\\' => {
                out.push('\\');
                out.push(c);
            }
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn outputs(found: &Found) -> Vec<(String, String)> {
    let mut md = String::from("# pl2pl kintone の解析 / kintone customization report\n\n処理の中身は変換していません。正規表現による検出なので、取りこぼしがありえます。\nThe logic is not converted. Detection is pattern-based and may miss things.\n");
    for (title, map) in [
        ("イベント / Events", &found.events),
        ("項目コード / Field codes", &found.fields),
        ("API の呼び出し / API calls", &found.apis),
    ] {
        md.push_str(&format!(
            "\n## {title} ({})\n\n| 名前 / name | 場所 / where |\n|---|---|\n",
            map.len()
        ));
        for (name, at) in map {
            md.push_str(&format!(
                "| `{}` | {} |\n",
                name.replace(['|', '`'], " "),
                places(at)
            ));
        }
    }
    if !found.notes.is_empty() {
        md.push_str("\n## 注意 / Notes\n\n");
        for n in &found.notes {
            md.push_str(&format!("- {n}\n"));
        }
    }
    let usable: Vec<&String> = found
        .fields
        .keys()
        .filter(|c| {
            c.len() <= 64
                && c.chars().all(|ch| ch.is_alphanumeric() || ch == '_')
                && !c.starts_with(char::is_numeric)
        })
        .take(200)
        .collect();
    let mut out = vec![];
    if !usable.is_empty() {
        let fields: Vec<String> = usable
            .iter()
            .map(|c| {
                format!(
                    "    {{ \"code\": {0}, \"label\": {0}, \"type\": \"text\" }}",
                    json_string(c)
                )
            })
            .collect();
        out.push((
            "rkintone-app.json".to_string(),
            format!(
                "{{\n  \"name\": \"imported\",\n  \"fields\": [\n{}\n  ]\n}}\n",
                fields.join(",\n")
            ),
        ));
        md.push_str("\n`rkintone-app.json` は RKintone の `rkintone.Apps/Create` に渡せる下書きです。型はすべて text なので直してください。\n`rkintone-app.json` is a draft body for RKintone's `rkintone.Apps/Create`; every type is text, so adjust it.\n");
    }
    out.push(("KINTONE.md".to_string(), md));
    out
}

/// kintone のフィールド定義の JSON(`app/form/fields` の応答)と、レコード・プロセス管理・一覧の JSON があれば、
/// RKintone の `rkintone.Kintone/Import` にそのまま渡せる本文を作る。定義が 1 つでなければ None。
pub fn import_body(jsons: &[(String, String)]) -> Option<(String, Vec<String>)> {
    let parsed: Vec<(&String, Value)> = jsons
        .iter()
        .filter_map(|(n, t)| {
            serde_json::from_str(t.trim_start_matches('\u{feff}'))
                .ok()
                .map(|v| (n, v))
        })
        .collect();
    let definitions: Vec<&(&String, Value)> =
        parsed.iter().filter(|(_, v)| is_definition(v)).collect();
    let [(name, definition)] = definitions.as_slice() else {
        return None;
    };
    let mut used = vec![(*name).clone()];
    let mut body = serde_json::json!({ "name": "imported", "definition": definition });
    let records: Vec<(&&String, &Value)> = parsed
        .iter()
        .filter_map(|(n, v)| {
            v.get("records")
                .filter(|r| r.as_array().is_some_and(|a| a.iter().all(Value::is_object)))
                .map(|r| (n, r))
        })
        .collect();
    if let [(name, list)] = records.as_slice() {
        used.push((**name).clone());
        body["records"] = (*list).clone();
    }
    // プロセス管理の設定(`app/status` の応答)
    let statuses: Vec<&(&String, Value)> = parsed
        .iter()
        .filter(|(_, v)| {
            v.get("states").is_some_and(Value::is_object)
                && v.get("actions").is_some_and(Value::is_array)
        })
        .collect();
    if let [(name, status)] = statuses.as_slice() {
        used.push((*name).clone());
        body["status"] = status.clone();
    }
    // 一覧の設定(`app/views` の応答)
    let views: Vec<&(&String, Value)> = parsed
        .iter()
        .filter(|(_, v)| {
            v.get("views").and_then(Value::as_object).is_some_and(|l| {
                !l.is_empty()
                    && l.values().all(|x| {
                        x.get("filterCond").is_some() || x.get("type").is_some_and(Value::is_string)
                    })
            })
        })
        .collect();
    if let [(name, list)] = views.as_slice() {
        used.push((*name).clone());
        body["views"] = list.clone();
    }
    Some((format!("{body:#}\n"), used))
}

fn is_definition(v: &Value) -> bool {
    v.get("properties")
        .and_then(Value::as_object)
        .is_some_and(|p| {
            !p.is_empty()
                && p.values().all(|f| {
                    f.get("type").is_some_and(Value::is_string)
                        && f.get("code").is_some_and(Value::is_string)
                })
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn events_fields_and_calls() {
        let src = "// 'app.record.ignored.show'\nkintone.events.on(['app.record.create.submit', 'app.record.edit.change.金額'], (event) => {\n  const r = event.record;\n  r.x = 1;\n  event.record['件名'].value = event.record.price.value;\n  /* record.hidden.value */\n  kintone.api(kintone.api.url('/k/v1/records.json', true), 'GET', {});\n  kintone.proxy(u, 'GET', {}, {});\n});\n";
        let mut f = Found::default();
        scan("a.js", src, &mut f);
        assert_eq!(
            f.events.keys().collect::<Vec<_>>(),
            ["app.record.create.submit", "app.record.edit.change.金額"]
        );
        assert_eq!(f.fields.keys().collect::<Vec<_>>(), ["price", "件名"]);
        assert_eq!(f.apis.keys().collect::<Vec<_>>(), ["/k/v1/records"]);
        assert!(f.fields["件名"].contains("a.js:5"));
        let out = outputs(&f);
        assert!(out[0].1.contains("\"code\": \"件名\"") && out[1].1.contains("kintone.proxy"));
    }

    #[test]
    fn ui_calls_are_reported() {
        let mut found = Found::default();
        scan("a.js", "kintone.events.on('app.record.edit.show', e => { kintone.app.record.setFieldShown('x', false); e.error = 'x'; return event; });", &mut found);
        let all = found.notes.join(
            "
",
        );
        assert!(all.contains("setFieldShown"), "{all}");
    }

    #[test]
    fn definition_json_becomes_an_import_body() {
        let file = |n: &str, t: &str| (n.to_string(), t.to_string());
        let jsons = vec![
            file("package.json", r#"{"name":"x","properties":{}}"#),
            file(
                "fields.json",
                r#"{"properties":{"件名":{"code":"件名","type":"SINGLE_LINE_TEXT"}}}"#,
            ),
            file("records.json", r#"{"records":[{"件名":{"value":"a"}}]}"#),
            file(
                "status.json",
                r#"{"enable":true,"states":{"未処理":{"index":"0"}},"actions":[]}"#,
            ),
            file(
                "views.json",
                r#"{"views":{"全件":{"type":"LIST","filterCond":""}}}"#,
            ),
        ];
        let (body, used) = import_body(&jsons).unwrap();
        let v: Value = serde_json::from_str(&body).unwrap();
        assert_eq!(
            used,
            ["fields.json", "records.json", "status.json", "views.json"]
        );
        assert!(v["views"]["views"]["全件"].is_object());
        assert!(v["status"]["states"]["未処理"].is_object());
        assert_eq!(v["records"][0]["件名"]["value"], "a");
        assert_eq!(
            v["definition"]["properties"]["件名"]["type"],
            "SINGLE_LINE_TEXT"
        );
        assert!(import_body(&jsons[..1]).is_none());
    }
}
