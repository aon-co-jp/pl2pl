//! One plain text element. Never discard attributes, code or nested elements.
use super::java_views::{extract, template};
const TAGS: &[&str] = &[
    "h1", "h2", "h3", "h4", "h5", "h6", "p", "span", "div", "main", "section", "strong", "em",
    "output", "small", "title", "label", "li", "button",
];
const JSP: &str = "<%@ page contentType=\"text/html; charset=UTF-8\" %>\n";
fn pattern(id: &str, tag: &str) -> Option<String> {
    let element = format!("<{tag}>@@</{tag}>");
    if let Some(java) = template(id) {
        return Some(format!(
            "// element: {tag}\n{}",
            java.replace("@@", "\"@@\"")
        ));
    }
    Some(match id{
        "html"|"svelte"=>element,
        "php"=>format!("<?php echo \"{element}\";"),
        "jsp"=>format!("{JSP}{element}"),
        "vue"=>format!("<template>{element}</template>"),
        "react"=>format!("export default function Page() {{\n  return {element};\n}}"),
        "rfarea"=>format!("pub fn page() -> String {{\n    use rfarea::Component;\n    format!(\"<{tag}>{{}}</{tag}>\", rfarea::Text(\"@@\").render())\n}}"),
        "reaxt"|"rporea"=>{
            let ns=if id=="reaxt"{"reaxt"}else{"rporea::reaxt"};
            format!("pub fn page() -> {ns}::react::VNode {{\n    use {ns}::react::VNode;\n    VNode::element(\"{tag}\").child(VNode::text(\"@@\")).build()\n}}")
        }
        _=>return None,
    })
}

fn unwrap_component<'a>(id: &str, s: &'a str) -> Option<&'a str> {
    match id {
        "html" | "svelte" => Some(s),
        "jsp" => Some(s.strip_prefix(JSP).unwrap_or(s).trim()),
        "vue" => Some(
            s.strip_prefix("<template>")?
                .strip_suffix("</template>")?
                .trim(),
        ),
        "react" => {
            let rest = s.strip_prefix("export default function ")?;
            let (name, body) = rest.split_once("()")?;
            if !matches!(name, "Home" | "Page" | "App" | "Index" | "Result") {
                return None;
            }
            let inner = body
                .trim()
                .strip_prefix('{')?
                .strip_suffix('}')?
                .trim()
                .strip_prefix("return ")?;
            let inner = inner.strip_suffix(';').unwrap_or(inner).trim();
            Some(
                inner
                    .strip_prefix('(')
                    .and_then(|t| t.strip_suffix(')'))
                    .unwrap_or(inner)
                    .trim(),
            )
        }
        _ => None,
    }
}

pub fn convert(from: &str, to: &str, src: &str) -> Result<String, String> {
    let from = from.strip_prefix("page-").ok_or("Select a page source")?;
    let to = to.strip_prefix("page-").ok_or("Select a page target")?;
    if src.len() > 16384 {
        return Err("Single element only / 単一要素のみ対応".into());
    }
    let normalized = src.replace("\r\n", "\n");
    let s = normalized.trim();
    let inner = unwrap_component(from, s);
    for tag in TAGS {
        let text = if let Some(html) = inner {
            extract(&pattern("html", tag).unwrap(), html)
        } else {
            extract(&pattern(from, tag).ok_or("Unsupported page source")?, s)
        };
        if let Some(t) = text {
            if t.is_empty()
                || t.trim() != t
                || !t
                    .chars()
                    .all(|c| c.is_alphanumeric() || " -_.,!?()/:+。、「」！？・".contains(c))
            {
                return Err("Plain text only / 属性・式・入れ子のある要素は変換できません".into());
            }
            let out = pattern(to, tag).ok_or("Unsupported page target")?;
            return Ok(out.replace("@@", t) + "\n");
        }
    }
    Err("Expected one text element / 入力例と同じ形式の要素を1つ指定してください".into())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_whitespace_not_scripts() {
        let vue = "<template>\n  <div>東京 2026</div>\n</template>";
        let action = convert("page-vue", "page-struts1", vue).unwrap();
        assert_eq!(
            convert("page-struts1", "page-html", &action).unwrap(),
            "<div>東京 2026</div>\n"
        );
        for s in [
            "<p onclick='x'>test</p>",
            "<p>{{user}}</p>",
            "<p>x</p><p>y</p>",
            "<script>alert(1)</script>",
            "<p>$BAD</p>",
        ] {
            assert!(convert("page-html", "page-rfarea", s).is_err());
        }
    }
}
