//! Portable numeric expressions. No execution of submitted code and no partial matches.
const FORMS: &[(&str, &str)] = &[
    ("expr", "@@"),
    ("expr-python", "print(@@)"),
    ("expr-javascript", "console.log(@@);"),
    ("expr-typescript", "const result: number = @@;\nconsole.log(result);"),
    ("expr-rjavascript", "const result = @@;\nconsole.log(result);"),
    ("expr-rtypescript", "fn main() {\n    println!(\"{}\", rtypescript::transpile(\"const result: number = @@; console.log(result);\"));\n}"),
    ("expr-php", "<?php\necho @@, PHP_EOL;"),
    ("expr-java", "class Main {\n    public static void main(String[] args) {\n        System.out.println(@@);\n    }\n}"),
    ("expr-rust", "fn main() {\n    let result: f64 = @@;\n    println!(\"{result}\");\n}"),
    ("expr-mojo", "def main():\n    var result: Float64 = @@\n    print(result)"),
    ("expr-rmojo", "def main():\n    print(@@)"),
    ("expr-rfastapi", "from rfastapi import mojo_endpoint\n\ndef calculate():\n    return @@\n\nresult = mojo_endpoint(calculate, {}, returns=float)\nprint(result())"),
    ("expr-html5", r#"<output id="result"></output><script>document.getElementById("result").textContent = String(@@);</script>"#),
    ("expr-bootstrap", r#"<output class="d-block p-3" id="result"></output><script>document.getElementById("result").textContent = String(@@);</script>"#),
    ("expr-css3", ".result { --result: calc(@@); }"),
    ("expr-rhtml", r#"fn main() {
    let result: f64 = @@;
    let page = format!("<output>{result}</output>");
    println!("{}", rhtml5::parse_document(&page).to_html());
}"#),
    ("expr-rcss", r#"fn main() {
    let rules = rcss3::parse_stylesheet(".result { --result: calc(@@); }");
    println!("{}", rcss3::stylesheet_to_string(&rules));
}"#),
    ("expr-rbootstrap", r#"fn main() {
    let result: f64 = @@;
    let sheet = rbootstrap::generate_stylesheet(&["d-block", "p-3"]);
    let css = rcss3::stylesheet_to_string(&sheet);
    println!("<style>{css}</style><output class=\"d-block p-3\">{result}</output>");
}"#),
    ("expr-react", "export function Result() {\n  return <output>{@@}</output>;\n}"),
    ("expr-vue", "<template><output>{{ @@ }}</output></template>"),
    ("expr-svelte", "<output>{@@}</output>"),
    ("expr-reaxt", r#"pub fn result() -> reaxt::react::VNode {
    use reaxt::react::VNode;
    let value: f64 = @@;
    VNode::element("output").child(VNode::text(value.to_string())).build()
}"#),
    ("expr-rporea", r#"pub fn result() -> rporea::reaxt::react::VNode {
    use rporea::reaxt::react::VNode;
    let value: f64 = @@;
    VNode::element("output").child(VNode::text(value.to_string())).build()
}"#),
    ("expr-rfarea", r#"pub fn result() -> String {
    use rfarea::Component;
    let value: f64 = @@;
    rfarea::Text(&value.to_string()).render()
}"#),
];

pub fn handles(id: &str) -> bool {
    id == "expr" || id.starts_with("expr-")
}
fn form(id: &str) -> Result<String, String> {
    if let Some(template) = id
        .strip_prefix("expr-")
        .and_then(super::java_views::template)
    {
        return Ok(template);
    }
    if id == "expr-jsp" {
        return Ok("<output>${@@}</output>".into());
    }
    FORMS
        .iter()
        .find(|(k, _)| *k == id)
        .map(|(_, s)| s.to_string())
        .ok_or_else(|| format!("Unknown expression format: {id}"))
}

struct Parser<'a> {
    rest: &'a str,
    output: String,
}
impl Parser<'_> {
    fn peek(&mut self) -> Option<u8> {
        self.rest = self.rest.trim_start_matches([' ', '\t']);
        self.rest.as_bytes().first().copied()
    }
    fn parse(&mut self, min: u8, depth: u8) -> Result<f64, String> {
        if depth > 32 {
            return Err("Expression too deep / 式の入れ子が深すぎます".into());
        }
        let mut value = match self.peek() {
            Some(b'(') => {
                self.rest = &self.rest[1..];
                self.output.push('(');
                let x = self.parse(0, depth + 1)?;
                if self.peek() != Some(b')') {
                    return Err("Missing ) / 閉じ括弧が必要です".into());
                }
                self.rest = &self.rest[1..];
                self.output.push(')');
                x
            }
            Some(b'-') => {
                self.rest = &self.rest[1..];
                if !matches!(self.peek(), Some(b'0'..=b'9')) {
                    return Err("Expected a negative literal / 負の数を指定してください".into());
                }
                self.output.push('-');
                -self.parse(3, depth + 1)?
            }
            Some(b'0'..=b'9') => {
                let n = self.rest.bytes().take_while(u8::is_ascii_digit).count();
                let mut end = n;
                if self.rest.as_bytes().get(n) == Some(&b'.') {
                    end += 1 + self.rest[n + 1..]
                        .bytes()
                        .take_while(u8::is_ascii_digit)
                        .count();
                    if end == n + 1 {
                        return Err("Expected decimal digits".into());
                    }
                }
                let number = &self.rest[..end];
                if (n > 1 && number.starts_with('0')) || end > 32 {
                    return Err(
                        "Invalid numeric literal / 数値の桁数か表記を確認してください".into(),
                    );
                }
                self.output.push_str(number);
                if n == end {
                    self.output.push_str(".0")
                }
                self.rest = &self.rest[end..];
                number.parse::<f64>().map_err(|e| e.to_string())?
            }
            _ => return Err("Expected a number / 数値を指定してください".into()),
        };
        loop {
            let (op, prec) = match self.peek() {
                Some(c @ (b'+' | b'-')) => (c, 1),
                Some(c @ (b'*' | b'/')) => (c, 2),
                _ => break,
            };
            if prec < min {
                break;
            }
            if self.rest.starts_with("--") {
                return Err("Ambiguous -- / 減算と負号の間に空白が必要です".into());
            }
            self.rest = &self.rest[1..];
            self.output.push(' ');
            self.output.push(op as char);
            self.output.push(' ');
            let rhs = self.parse(prec + 1, depth + 1)?;
            value = match op {
                b'+' => value + rhs,
                b'-' => value - rhs,
                b'*' => value * rhs,
                _ if rhs == 0.0 => return Err("Division by zero / 0 では割れません".into()),
                _ => value / rhs,
            };
            if !value.is_finite() {
                return Err("Non-finite result / 計算範囲外です".into());
            }
        }
        Ok(value)
    }
}

pub fn convert(from: &str, to: &str, src: &str) -> Result<String, String> {
    let template = form(from)?;
    let (head, tail) = template.split_once("@@").unwrap();
    let normalized = src.replace("\r\n", "\n");
    let input = normalized
        .trim()
        .strip_prefix(head)
        .and_then(|s| s.strip_suffix(tail))
        .ok_or("Expected the sample wrapper / 入力例と同じ形式で式を指定してください")?;
    if input.len() > 4096 {
        return Err("Expression too long / 式が長すぎます".into());
    }
    let mut p = Parser {
        rest: input,
        output: String::new(),
    };
    p.parse(0, 0)?;
    if p.peek().is_some() || p.output.len() > 4096 {
        return Err("Unsupported expression / 未対応の式です".into());
    }
    Ok(form(to)?.replace("@@", &p.output) + "\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn round_trip() {
        for sample in ["(1.5 + 1 / 3) * 2", "-3 + 2 * (5 - 4) / 7", "1 / 2 + 3 / 4"] {
            let expected = convert("expr", "expr", sample).unwrap();
            for (a, _) in FORMS {
                let first = convert("expr", a, sample).unwrap();
                for (b, _) in FORMS {
                    let result = convert(a, b, &first).unwrap();
                    assert_eq!(convert(b, "expr", &result).unwrap(), expected);
                }
            }
        }
    }
    #[test]
    fn reject_unknown() {
        for src in [
            "",
            "1 / (3 - 3)",
            "1 + foo()",
            "1;exit()",
            "1/*x*/2",
            "--3",
            "01",
            "1e10",
            "1..2",
            "1 + 2\n3",
            "1 + 🧮",
            "1//3",
            "1--2",
        ] {
            assert!(convert("expr", "expr-java", src).is_err(), "{src}");
        }
        assert!(convert("expr-python", "expr", "print(1)\nprint(2)").is_err());
    }
}
