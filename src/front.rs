//! 画面側の部品の選択(`pl2pl web` の `--html` `--css` `--script` `--ui`)。
//! 標準(HTML5・CSS3・TypeScript・Bootstrap の CDN)か、姉妹の Rust 実装(RHTML・RCSS・RTypeScript・
//! RBootStrap)かを選ぶ。出力はどちらもブラウザがそのまま読める HTML・CSS・JavaScript。
//! RHTML・RCSS は生成した HTML・CSS を読み直して書き出すのに使う。
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Front {
    pub rhtml: bool,
    pub rcss: bool,
    /// `None` は TypeScript(標準)
    pub script: Option<String>,
    pub rbootstrap: bool,
}

impl Front {
    pub fn new(
        html: Option<&str>,
        css: Option<&str>,
        script: Option<&str>,
        ui: Option<&str>,
    ) -> Result<Front, String> {
        let pick = |flag: &str, value: Option<&str>, standard: &str, ours: &str| {
            match value {
            None => Ok(false),
            Some(v) if v == standard => Ok(false),
            Some(v) if v == ours => Ok(true),
            Some(v) => Err(format!("{flag} は {standard} | {ours} から選んでください(指定: {v}) / choose {standard} or {ours} for {flag}")),
        }
        };
        let script = match script {
            None | Some("typescript") => None,
            Some(v @ ("rtypescript" | "javascript")) => Some(v.to_string()),
            Some("rjavascript") => return Err("RJavaScript はまだ実装が無いので選べません(javascript か rtypescript を選んでください)。/ RJavaScript has no implementation yet and cannot be selected (choose javascript or rtypescript).".into()),
            Some(v) => return Err(format!("--script は typescript | rtypescript | javascript から選んでください(指定: {v})")),
        };
        Ok(Front {
            rhtml: pick("--html", html, "html5", "rhtml")?,
            rcss: pick("--css", css, "css3", "rcss")?,
            script,
            rbootstrap: pick("--ui", ui, "bootstrap", "rbootstrap")?,
        })
    }

    pub fn is_standard(&self) -> bool {
        *self == Front::default()
    }
}

/// `out` の下の画面(`web/index.html`)すべてに選択を反映する。行ったことと、できなかったことを返す。
pub fn apply(out: &Path, front: &Front) -> (usize, Vec<String>) {
    let mut pages: Vec<PathBuf> = vec![];
    for dir in [out.to_path_buf(), out.join("cobol"), out.join("legacy")] {
        if dir.join("web/index.html").is_file() {
            pages.push(dir.join("web"));
        }
    }
    let mut notes = vec![];
    for web in &pages {
        apply_one(web, front, &mut notes);
    }
    (pages.len(), notes)
}

fn html_classes(html: &str) -> Vec<String> {
    let mut sink = rhtml5::CollectingSink::default();
    rhtml5::tokenize(html, &mut sink);
    let mut classes = Vec::new();
    for token in sink.tokens {
        if let rhtml5::Token::StartTag { attrs, .. } = token {
            if let Some(attr) = attrs.iter().find(|a| a.name.eq_ignore_ascii_case("class")) {
                classes.extend(attr.value.split_ascii_whitespace().map(str::to_owned));
            }
        }
    }
    classes.sort();
    classes.dedup();
    classes
}

fn apply_one(web: &Path, front: &Front, notes: &mut Vec<String>) {
    let read = |name: &str| std::fs::read_to_string(web.join(name));
    let write = |name: &str, text: &str| {
        let _ = std::fs::write(web.join(name), text);
    };
    let mut html = match read("index.html") {
        Ok(text) => text,
        Err(e) => {
            notes.push(format!(
                "index.html を読み込めません / cannot read index.html: {e}"
            ));
            return;
        }
    };
    let mut css = String::new();
    if front.rbootstrap || front.rcss {
        match read("style.css") {
            Ok(text) => css = text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                notes.push(format!(
                    "style.css を読み込めません / cannot read style.css: {e}"
                ));
                return;
            }
        }
    }
    if front.rbootstrap {
        let classes = html_classes(&html);
        let (known, unknown): (Vec<&str>, Vec<&str>) = classes
            .iter()
            .map(String::as_str)
            .partition(|c| rbootstrap::resolve_class(c).is_some());
        css.push_str("\n/* RBootStrap */\n");
        css.push_str(&rcss3::stylesheet_to_string(
            &rbootstrap::generate_stylesheet(&known),
        ));
        css.push('\n');
        let link = regex::Regex::new(r#"[ \t]*<link rel="stylesheet" href="https://cdn\.jsdelivr\.net/npm/bootstrap[^>]*>\r?\n?"#).unwrap();
        html = link.replace_all(&html, "").into_owned();
        write("style.css", &css);
        write("index.html", &html);
        if !unknown.is_empty() {
            notes.push(format!("RBootStrap にまだ無いクラス(見た目が付きません): {} / classes RBootStrap does not have yet: {}", unknown.join(" "), unknown.join(" ")));
        }
    }
    if front.rcss {
        let rules = rcss3::parse_stylesheet(&css);
        let text = rcss3::stylesheet_to_string(&rules);
        if rules.is_empty() || rcss3::parse_stylesheet(&text) != rules {
            notes.push("RCSS で読み直すと内容が変わるので、style.css はそのままにしました / style.css left as is (RCSS round trip differs)".into());
        } else {
            write("style.css", &format!("{text}\n"));
        }
    }
    if front.rhtml {
        let text = rhtml5::parse_document(&html).to_html();
        // 読み直して同じになり、画面の部品が残っている場合だけ置き換える
        let kept = [
            "<title>",
            "id=\"name\"",
            "id=\"go\"",
            "id=\"out\"",
            "app.js",
        ]
        .iter()
        .all(|k| !html.contains(k) || text.contains(k));
        if kept && rhtml5::parse_document(&text).to_html() == text {
            let doctype = if text.to_ascii_lowercase().starts_with("<!doctype") {
                ""
            } else {
                "<!doctype html>\n"
            };
            write("index.html", &format!("{doctype}{text}\n"));
        } else {
            notes.push("RHTML で読み直すと内容が変わるので、index.html はそのままにしました / index.html left as is (RHTML round trip differs)".into());
        }
    }
    match front.script.as_deref() {
        Some("rtypescript") if web.join("app.ts").is_file() => match read("app.ts") {
            Ok(text) => write("app.js", &rtypescript::transpile(&text)),
            Err(e) => notes.push(format!("app.ts を読み込めません / cannot read app.ts: {e}")),
        },
        Some("javascript") => {
            for name in ["app.ts", "tsconfig.json"] {
                let _ = std::fs::remove_file(web.join(name));
            }
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn class_names_in_text_elements_are_not_page_classes() {
        let html = r#"<script>const x = "<i class='fake'>";</script>
            <textarea><b class="sample"></b></textarea><div class="btn"></div>"#;
        assert_eq!(html_classes(html), ["btn"]);
    }

    #[test]
    fn invalid_utf8_is_not_replaced_with_empty_input() {
        let web = std::env::temp_dir().join(format!("pl2pl-front-{}", std::process::id()));
        std::fs::create_dir(&web).unwrap();
        let front = Front {
            rbootstrap: true,
            ..Front::default()
        };
        for name in ["index.html", "style.css"] {
            std::fs::write(web.join("index.html"), "<div></div>").unwrap();
            std::fs::write(web.join(name), [0xff]).unwrap();
            let mut notes = Vec::new();
            apply_one(&web, &front, &mut notes);
            assert_eq!(std::fs::read(web.join(name)).unwrap(), [0xff]);
            assert!(notes.iter().any(|note| note.contains(name)));
        }
        std::fs::remove_dir_all(web).unwrap();
    }

    #[test]
    fn bootstrap_only_uses_real_class_attributes() {
        let html = r#"<!-- class="ignored" --><div data-class="skip" CLASS = 'btn d-flex'>
            <i class=active></i><b class="btn"></b></div>"#;
        assert_eq!(html_classes(html), ["active", "btn", "d-flex"]);
    }

    #[test]
    fn choices() {
        assert!(Front::new(None, None, None, None).unwrap().is_standard());
        assert!(Front::new(
            Some("html5"),
            Some("css3"),
            Some("typescript"),
            Some("bootstrap")
        )
        .unwrap()
        .is_standard());
        let f = Front::new(
            Some("rhtml"),
            Some("rcss"),
            Some("rtypescript"),
            Some("rbootstrap"),
        )
        .unwrap();
        assert!(f.rhtml && f.rcss && f.rbootstrap);
        assert!(Front::new(None, None, Some("rjavascript"), None).is_err());
        assert!(Front::new(Some("x"), None, None, None).is_err());
    }
}
