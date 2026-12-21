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
    let idx = target_index(target)?;
    let s = source.trim();
    for tag in TAGS {
        if let Some(text) = s
            .strip_prefix(&format!("<{tag}>"))
            .and_then(|x| x.strip_suffix(&format!("</{tag}>")))
        {
            if !valid_text(text) {
                break;
            }
            return Ok(TEMPLATES[idx].replace("TAG", tag).replace("@@", text) + "\n");
        }
    }
    Err("expected a single plain text element".into())
}
fn target_index(target: &str) -> Result<usize, String> {
    let idx = match target {
        "html" | "svelte" => 0,
        "vue" => 1,
        "react" => 2,
        "rfarea" => 3,
        "reaxt" => 4,
        _ => return Err("unsupported target".into()),
    };
    Ok(idx)
}
fn valid_text(text: &str) -> bool {
    !(text.is_empty()
        || text.trim() != text
        || !text
            .chars()
            .all(|c| c.is_alphanumeric() || " -_.,!?()/:+。、「」！？・".contains(c)))
}
#[cfg(not(target_arch = "wasm32"))]
pub fn runtime_convert(source: &str, target: &str) -> Result<String, String> {
    use rmojo::Value::{Int, Str};
    if source.len() > 16384 {
        return Err("single element too large".into());
    }
    let idx = target_index(target)?;
    let (functions, _) = include_str!("../page.mojo")
        .split_once("def main()")
        .ok_or("missing template entry")?;
    let code = format!("{}\n{}", functions, include_str!("../parse.mojo"));
    let program = rmojo::compile_source(&rmojo::mojo_syntax::to_python(&code)?)?;
    let call = |name: &str, args: &[rmojo::Value]| match program.call(name, args)? {
        Str(s) => Ok(s),
        _ => Err(String::from("expected string from RMojo")),
    };
    let input = Str(source.trim().to_owned());
    let tag = call("parse_tag", std::slice::from_ref(&input))?;
    let text = call("parse_text", &[input, Str(tag.clone())])?;
    if !TAGS.contains(&tag.as_str()) || !valid_text(&text) {
        return Err("plain text only".into());
    }
    let out = call("convert", &[Str(tag), Str(text), Int(idx as i64)])?;
    Ok(out + "\n")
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
            #[cfg(not(target_arch = "wasm32"))]
            assert_eq!(runtime_convert(&input, target), convert(&input, target));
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
        #[cfg(not(target_arch = "wasm32"))]
        assert!(runtime_convert(input, "react").is_err());
        assert!(convert(input, "react").is_err());
    }
    assert!(convert("<p>x</p>", "unknown").is_err());
}
