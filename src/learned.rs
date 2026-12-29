//! `tools/learn.py` が覚えた変換規則(本物の Rust と出力が一致したものだけが `knowledge/rules.json` に入る)。
//! `PL2PL_RULES` に別の JSON を指すと、その規則も使う(学習中の候補の試験用)。

use serde_json::Value;

const BUILT_IN: &str = include_str!("../knowledge/rules.json");

fn rules() -> &'static [Value] {
    static RULES: std::sync::OnceLock<Vec<Value>> = std::sync::OnceLock::new();
    RULES.get_or_init(|| {
        let extra = std::env::var_os("PL2PL_RULES")
            .and_then(|p| std::fs::read_to_string(p).ok())
            .unwrap_or_default();
        [extra.as_str(), BUILT_IN]
            .iter()
            .filter_map(|s| serde_json::from_str::<Value>(s).ok())
            .flat_map(|v| v.as_array().cloned().unwrap_or_default())
            .collect()
    })
}

/// `{x}` `{a0}` … を一度に置き換える(置き換えた中身は再び置き換えない)。
fn fill(template: &str, values: &[&str]) -> Option<String> {
    let mut out = String::from("(");
    let mut rest = template;
    while let Some(i) = rest.find('{') {
        out.push_str(&rest[..i]);
        let tail = &rest[i..];
        let found = values.iter().enumerate().find_map(|(n, v)| {
            let name = if n == 0 {
                "{x}".to_string()
            } else {
                format!("{{a{}}}", n - 1)
            };
            tail.strip_prefix(name.as_str()).map(|t| (*v, t))
        });
        match found {
            Some((v, t)) => {
                out.push_str(v);
                rest = t;
            }
            None => {
                out.push('{');
                rest = &tail[1..];
            }
        }
    }
    out.push_str(rest);
    out.push(')');
    Some(out)
}

/// 受け手と引数の型が同じ規則があれば、(Python の式, 戻りの型の名前)。
pub fn apply(receiver: &str, method: &str, x: &str, args: &[(&str, String)]) -> Option<(String, String)> {
    let types: Vec<&str> = args.iter().map(|a| a.1.as_str()).collect();
    let key = format!("{receiver}.{method}({})", types.join(","));
    let rule = rules().iter().find(|r| r["key"].as_str() == Some(&key))?;
    let mut values = vec![x];
    values.extend(args.iter().map(|a| a.0));
    Some((
        fill(rule["py"].as_str()?, &values)?,
        rule["ret"].as_str()?.to_string(),
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn placeholders_are_replaced_once() {
        assert_eq!(super::fill("f({x}, {a0}, {})", &["{a0}", "b"]).unwrap(), "(f({a0}, b, {}))");
    }
}
