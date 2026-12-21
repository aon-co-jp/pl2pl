const TEMPLATES: [&str; 5] = include!(concat!(env!("OUT_DIR"), "/templates.rs"));
const TAGS: &[&str] = &[
    "h1", "h2", "h3", "h4", "h5", "h6", "p", "span", "div", "main", "section", "strong", "em",
    "output", "small", "title", "label", "li", "button",
];

#[cfg_attr(target_arch = "wasm32", wasm_bindgen::prelude::wasm_bindgen)]
pub fn convert(source: &str, target: &str) -> Result<String, String> {
    if source.len() > 16384 {
        return Err("single element too large".into());
    }
    let idx = match target {
        "html" | "svelte" => 0,
        "vue" => 1,
        "react" => 2,
        "rfarea" => 3,
        "reaxt" => 4,
        _ => return Err("unsupported target".into()),
    };
    let s = source.trim();
    for tag in TAGS {
        if let Some(text) = s
            .strip_prefix(&format!("<{tag}>"))
            .and_then(|x| x.strip_suffix(&format!("</{tag}>")))
        {
            if text.is_empty()
                || text.trim() != text
                || !text
                    .chars()
                    .all(|c| c.is_alphanumeric() || " -_.,!?()/:+。、「」！？・".contains(c))
            {
                break;
            }
            return Ok(TEMPLATES[idx].replace("TAG", tag).replace("@@", text) + "\n");
        }
    }
    Err("expected a single plain text element".into())
}
#[cfg(test)]
#[path = "../../src/java_views.rs"]
mod java_views;
#[cfg(test)]
#[path = "../../src/page_bridge.rs"]
mod page_bridge;
#[test]
fn parity() {
    for tag in TAGS {
        for target in ["html", "svelte", "vue", "react", "rfarea", "reaxt"] {
            let input = format!(" <{tag}>東京 TAG-42!</{tag}>\r\n");
            assert_eq!(
                convert(&input, target),
                page_bridge::convert("page-html", &format!("page-{target}"), &input)
            );
        }
    }
    for input in [
        "<p></p>",
        "<p hidden>x</p>",
        "<p>{code}</p>",
        "<p><b>x</b></p>",
        "<p> x</p>",
        "<p>x</div>",
        &"x".repeat(16385),
    ] {
        assert!(convert(input, "react").is_err());
    }
    assert!(convert("<p>x</p>", "unknown").is_err());
}
