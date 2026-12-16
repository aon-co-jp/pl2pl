//! Offline field definitions only. Reject unknown metadata and duplicate codes.
use serde_json::{json, Value};

pub fn convert(from: &str, to: &str, source: &str) -> Result<String, String> {
    let is_native = |s: &str| matches!(s, "rkintone" | "raccess");
    if ![from, to].iter().all(|s| is_native(s) || *s == "kintone") {
        return Err("Use kintone, rkintone or raccess".into());
    }
    let doc: Value = serde_json::from_str(source).map_err(|e| e.to_string())?;
    let err = "Expected only fields or properties / 項目定義のみ対応";
    let obj = doc.as_object().filter(|m| m.len() == 1).ok_or(err)?;
    let mut rows = Vec::new();
    if is_native(from) {
        for v in obj.get("fields").and_then(Value::as_array).ok_or(err)? {
            rows.push((None, v));
        }
    } else {
        for (key, v) in obj
            .get("properties")
            .and_then(Value::as_object)
            .ok_or(err)?
        {
            rows.push((Some(key.as_str()), v));
        }
    }
    let mut fields = Vec::new();
    let mut props = serde_json::Map::new();
    for (key, row) in rows {
        if row
            .as_object()
            .ok_or(err)?
            .keys()
            .any(|k| !matches!(k.as_str(), "code" | "label" | "type" | "required"))
        {
            return Err("Unsupported field metadata".into());
        }
        let code = match row.get("code") {
            Some(v) => v.as_str().ok_or(err)?,
            None => key.ok_or(err)?,
        };
        if key.is_some_and(|k| k != code)
            || code.is_empty()
            || code.chars().count() > 64
            || code.starts_with(char::is_numeric)
            || !code.chars().all(|c| c == '_' || c.is_alphanumeric())
            || props.contains_key(code)
        {
            return Err(format!("Invalid or duplicate field: {code}"));
        }
        let types = [
            ("text", "SINGLE_LINE_TEXT"),
            ("number", "NUMBER"),
            ("date", "DATE"),
        ];
        let (native, kintone) = types
            .into_iter()
            .find(|(n, k)| row["type"] == if is_native(from) { *n } else { *k })
            .ok_or_else(|| format!("Unsupported field type: {code}"))?;
        let label = match row.get("label") {
            None => code,
            Some(v) => v.as_str().ok_or(err)?,
        };
        let required = match row.get("required") {
            None => false,
            Some(v) => v.as_bool().ok_or(err)?,
        };
        let mut f = json!({"code":code,"label":label,"required":required,"type":native});
        fields.push(f.clone());
        f["type"] = json!(kintone);
        props.insert(code.to_owned(), f);
    }
    let output = if is_native(to) {
        json!({"fields":fields})
    } else {
        json!({"properties":props})
    };
    serde_json::to_string_pretty(&output).map_err(|e| e.to_string())
}
#[test]
fn field_round_trip() {
    let src = r#"{"fields":[{"code":"名前","type":"text","label":"氏名","required":true},{"code":"qty","type":"number","label":"数","required":false},{"code":"day","type":"date","label":"日","required":false}]}"#;
    let k = convert("raccess", "kintone", src).unwrap();
    for code in ["null", "123", "false"] {
        let invalid = format!(r#"{{"properties":{{"day":{{"code":{code},"type":"DATE"}}}}}}"#);
        assert!(convert("kintone", "raccess", &invalid).is_err());
    }
    assert_eq!(
        serde_json::from_str::<Value>(&convert("kintone", "rkintone", &k).unwrap()).unwrap(),
        serde_json::from_str::<Value>(src).unwrap()
    );
    for bad in [
        src.replace("number", "calc"),
        src.replace("qty", "day"),
        src.replace("required", "formula"),
    ] {
        assert!(convert("rkintone", "kintone", &bad).is_err());
    }
}
