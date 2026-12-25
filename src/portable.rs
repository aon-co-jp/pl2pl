//! Strict line-oriented calculator subset. Reject unknown statements atomically.
#[path = "java_views.rs"]
pub(crate) mod java_views;
#[path = "math_bridge.rs"]
mod math_bridge;
#[path = "memffi.rs"]
mod memffi;
#[path = "memport.rs"]
mod memport;
#[path = "page_bridge.rs"]
mod page_bridge;

pub(crate) type Syntax = [&'static str; 7];
pub(crate) const LANGS:&[Syntax]=&[
["c","#include <stdio.h>\nint main(void) {","return 0;\n}","int x = #;","x += #;","x -= #;",r#"printf("%d\n", x);"#],
["cpp","#include <iostream>\nint main() {","return 0;\n}","int x = #;","x += #;","x -= #;",r#"std::cout << x << '\n';"#],
["fortran","program calc\nimplicit none\ninteger :: x","end program calc","x = #","x = x + #","x = x - #","print '(i0)', x"],
["pascal","program calc;\nvar x: longint;\nbegin","end.","x := #;","x := x + #;","x := x - #;","writeln(x);"],
["csharp","","","int x = #;","x += #;","x -= #;","System.Console.WriteLine(x);"],
["fsharp","","","let mutable x = #","x <- x + #","x <- x - #",r#"printfn "%d" x"#],
["vba","Sub Main()\nDim x As Long","End Sub","x = #","x = x + #","x = x - #","Debug.Print x"],
["python","","","x = #","x += #","x -= #","print(x)"],
["elixir","","","x = #","x = x + #","x = x - #","IO.puts(x)"],
["ruby","","","x = #","x += #","x -= #","puts x"],
["lua","","","local x = #","x = x + #","x = x - #","print(x)"],
["javascript","","","let x = #;","x += #;","x -= #;","console.log(x);"],
["perl","","","my $x = #;","$x += #;","$x -= #;",r#"print "$x\n";"#],
["php","<?php","","$x = #;","$x += #;","$x -= #;","echo $x, PHP_EOL;"],
["rust","fn main() {","}","let mut x: i32 = #;","x += #;","x -= #;",r#"println!("{x}");"#],
["java","class Main {\npublic static void main(String[] args) {","}\n}","int x = #;","x += #;","x -= #;","System.out.println(x);"],
["cobol",">>SOURCE FORMAT FREE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. CALC.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 X PIC S9(9).\n01 EDITED-X PIC -(9)9.\nPROCEDURE DIVISION.","STOP RUN.","MOVE # TO X","ADD # TO X","SUBTRACT # FROM X","MOVE X TO EDITED-X DISPLAY FUNCTION TRIM(EDITED-X)"],
["go","package main\nimport \"fmt\"\nfunc main() {","}","x := #","x += #","x -= #","fmt.Println(x)"],
["kotlin","fun main() {","}","var x = #","x += #","x -= #","println(x)"],
["swift","import Foundation\n","", "var x = #","x += #","x -= #","print(x)"],
["dart","void main() {","}","var x = #;","x += #;","x -= #;","print(x);"],
["bash","","","x=#","x=$((x + #))","x=$((x - #))","echo $x"],
["bc","","","x=#","x=x+#","x=x-#","x"],
["fish","","","set x #","set x (math $x + #)","set x (math $x - #)","echo $x"],
["scheme","","","(define x #)","(set! x (+ x #))","(set! x (- x #))","(display x) (newline)"],
["ocaml","","","let x = ref #;;","x := !x + #;;","x := !x - #;;","print_endline (string_of_int !x);;"],
["forth","variable x","bye","# x !","# x +!","# negate x +!","x @ 0 .r cr"],
["tcl","","","set x #","incr x #","incr x -#","puts $x"],
["raku","","","my $x = #;","$x += #;","$x -= #;","say $x;"],
["racket","#lang racket","","(define x #)","(set! x (+ x #))","(set! x (- x #))","(displayln x)"],
["awk","BEGIN {","}","x = #","x += #","x -= #","printf \"%.0f\\n\", x"],
["gleam","import gleam/int\nimport gleam/io\npub fn main() {","let _ = x\nNil\n}","let x = #","let x = x + #","let x = x - #","io.println(int.to_string(x))"],
["nim","","","var x = #","x += #","x -= #","echo x"],
["crystal","","","x = #","x += #","x -= #","puts x"],
["julia","function main()","end\nmain()","x = #","x += #","x -= #","println(x)"],
["typescript","","","let x: number = #;","x += #;","x -= #;","console.log(x);"],
["scala","object Main {\ndef main(args: Array[String]): Unit = {","}\n}","var x = #","x += #","x -= #","println(x)"],
];
fn language(name: &str) -> Result<&'static Syntax, String> {
    let name = match name {
        "vcpp" | "c++" => "cpp",
        "c#" => "csharp",
        "f#" => "fsharp",
        "excel-vba" | "access-vba" => "vba",
        "golang" => "go",
        "kt" => "kotlin",
        "swift5" => "swift",
        "scala3" => "scala",
        other => other,
    };
    LANGS.iter().find(|l| l[0] == name).ok_or_else(|| {
        format!(
            "Choose / 選択: {}",
            LANGS.iter().map(|l| l[0]).collect::<Vec<_>>().join(", ")
        )
    })
}
#[cfg(not(pl2pl_rmojo))]
fn number(pattern: &str, line: &str) -> Option<i32> {
    let (a, b) = pattern.split_once('#')?;
    let raw = line.strip_prefix(a)?.strip_suffix(b)?;
    let n = raw.parse::<i32>().ok()?;
    ((0..=999_999_999).contains(&n) && raw == n.to_string()).then_some(n)
}
fn convert(from: &Syntax, to: &Syntax, src: &str) -> Result<String, String> {
    // Fold keywords only for these literal-free calculator grammars.
    let src = src.strip_prefix('\u{feff}').unwrap_or(src);
    let normalized;
    let src = match from[0] {
        "cobol" => {
            normalized = src.to_ascii_uppercase();
            &normalized
        }
        "fortran" | "pascal" => {
            normalized = src.to_ascii_lowercase();
            &normalized
        }
        _ => src,
    };
    let js = matches!(from[0], "javascript" | "typescript");
    let mut lines = src
        .lines()
        .enumerate()
        .map(|(i, s)| {
            // This grammar accepts only integer operations, with no strings or regex literals.
            let code = if js {
                s.split_once("//").map_or(s, |(head, _)| head)
            } else {
                s
            };
            (i + 1, code.trim())
        })
        .filter(|(_, s)| !s.is_empty())
        .collect::<Vec<_>>()
        .into_iter();
    // A calculation without output must not import fmt or leave x unused.
    let quiet_go = from[0] == "go" && !src.lines().any(|line| line.trim() == from[6]);
    let header = if quiet_go {
        "package main\nfunc main() {"
    } else {
        from[1]
    };
    for expected in header.lines() {
        if lines.next().map(|(_, s)| s) != Some(expected) {
            return Err(format!("Expected: {expected}"));
        }
    }
    for expected in from[2].lines().rev() {
        if lines.next_back().map(|(_, s)| s) != Some(expected) {
            return Err(format!("Expected: {expected}"));
        }
    }
    if quiet_go && lines.next_back().map(|(_, s)| s) != Some("_ = x") {
        return Err("Expected: _ = x".into());
    }
    #[cfg(pl2pl_rmojo)]
    return crate::self_rmojo::convert(from, to, lines);
    #[cfg(not(pl2pl_rmojo))]
    {
        let mut printed = false;
        let mut out = Vec::new();
        if !to[1].is_empty() {
            out.push(to[1].to_string());
        }
        let mut value = None;
        for (i, line) in lines {
            let terminated;
            let line = if js && !line.ends_with(';') {
                terminated = format!("{line};");
                terminated.as_str()
            } else {
                line
            };
            let error = || {
                format!("Line {i}: unsupported statement or out of range / 未対応の文または範囲外")
            };
            let (op, n, next) = if let Some(x) = value {
                if line == from[6] {
                    printed = true;
                    out.push(to[6].into());
                    continue;
                }
                if let Some(n) = number(from[4], line) {
                    (4, n, x + n)
                } else if let Some(n) = number(from[5], line) {
                    (5, n, x - n)
                } else {
                    return Err(error());
                }
            } else {
                let n = number(from[3], line).ok_or_else(error)?;
                (3, n, n)
            };
            if !(-999_999_999..=999_999_999).contains(&next) {
                return Err(error());
            }
            value = Some(next);
            out.push(to[op].replace('#', &n.to_string()));
        }
        if value.is_none() {
            return Err("Missing initialization / 初期化が必要です".into());
        }
        if to[0] == "go" && !printed {
            out[0] = "package main\nfunc main() {".into();
            out.push("_ = x".into());
        }
        if !to[2].is_empty() {
            out.push(to[2].into());
        }
        Ok(out.join("\n") + "\n")
    }
}
// A single ordinary Unicode string named title. Match entire templates, never
// evaluate source expressions or approximate unsupported template languages.
const TITLES: &[(&str, &str)] = &[
    ("genshi", r#"<h1 xmlns:py="http://genshi.edgewall.org/" py:content="title"></h1>"#),
    ("liquid", "<h1>{{ title | escape }}</h1>"),
    ("haml", "%h1&= title"),
    ("slim", "h1= title"),
    ("chameleon", r#"<h1 tal:content="title"></h1>"#),
    ("yattag", "with tag('h1'):\n    text(title)"),
    ("dominate", "h1(title)"),
    ("django", "<h1>{{ title|force_escape }}</h1>"),
    ("jinja2", "<h1>{{ title|e }}</h1>"),
    ("mako", "<h1>${title | h}</h1>"),
    ("bottle", "<h1>{{title}}</h1>"),
    ("tornado", "<h1>{{ title }}</h1>"),
    ("blade", "<h1>{{ $title }}</h1>"),
    ("twig", "<h1>{{ title|e('html') }}</h1>"),
    ("rails", "<h1><%= title %></h1>"),
    ("erb", "<h1><%= ERB::Util.html_escape(title) %></h1>"),
    ("mojolicious", "<h1><%= stash('title') %></h1>"),
    ("go-html-template", "<h1>{{.Title}}</h1>"),
    ("thymeleaf", r#"<h1 th:text="${title}"></h1>"#),
    ("razor", "<h1>@Model.Title</h1>"),
    ("askama", "<h1>{{ title|escape }}</h1>"),
    ("heex", "<h1>{@title}</h1>"),
    ("pug", "h1= title"),
    ("ejs", "<h1><%= title %></h1>"),
    ("eta", "<h1><%= it.title %></h1>"),
    ("handlebars", "<h1>{{title}}</h1>"),
    ("nunjucks", "<h1>{{ title | escape }}</h1>"),
    ("react", "export function Heading({ title }) {\n  return <h1>{title}</h1>;\n}"),
    ("vue", "<script setup>defineProps({ title: String })</script>\n<template><h1>{{ title }}</h1></template>"),
    ("svelte", "<script>export let title;</script>\n<h1>{title}</h1>"),
];

fn title_template(name: &str) -> Option<&'static str> {
    TITLES
        .iter()
        .find(|(key, _)| *key == name)
        .map(|(_, template)| *template)
}

// Static text only. Never discard template expressions or event attributes.
const VIEWS: &[(&str, &str)] = &[
    ("html", "<h1>@</h1>"),
    (
        "phoenix",
        r#"defmodule Heading do
  use Phoenix.Component
  def heading(assigns) do
    ~H"""
    <h1>@</h1>
    """
  end
end"#,
    ),
    (
        "rfarea",
        r#"pub fn heading() -> String {
    use rfarea::Component;
    format!("<h1>{}</h1>", rfarea::Text("@").render())
}"#,
    ),
    (
        "rpoem",
        r#"pub fn heading() -> open_runo_poem_compat::hyper_compat::Response {
    open_runo_poem_compat::hyper_compat::html_response(open_runo_poem_compat::StatusCode::OK, "<h1>@</h1>")
}"#,
    ),
    (
        "rporea",
        r#"pub fn heading() -> rporea::reaxt::react::VNode {
    use rporea::reaxt::react::VNode;
    VNode::element("h1").child(VNode::text("@")).build()
}"#,
    ),
    (
        "react",
        r#"export function Heading() {
  return <h1>@</h1>;
}"#,
    ),
    ("vue", "<template><h1>@</h1></template>"),
];
fn view(from: &str, to: &str, src: &str) -> Result<String, String> {
    let normalized = src.replace("\r\n", "\n");
    if title_template(from) == Some(normalized.trim()) {
        return title_template(to)
            .map(|body| format!("{body}\n"))
            .ok_or_else(|| {
                format!("Cannot preserve title binding in {to} / title を保持できません")
            });
    }
    let template = |key: &str| {
        VIEWS
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, s)| *s)
            .ok_or_else(|| format!("Unknown component format: {key}"))
    };
    let (head, tail) = template(from)?.split_once('@').unwrap();
    let text = normalized
        .trim()
        .strip_prefix(head)
        .and_then(|v| v.strip_suffix(tail))
        .filter(|s| {
            !s.is_empty()
                && s.trim() == *s
                && s.chars()
                    .all(|c| c.is_alphanumeric() || " -_.,!。、「」".contains(c))
        })
        .ok_or("Expected a plain static h1 / 静的な見出しのみ対応")?;
    Ok(template(to)?.replace('@', text) + "\n")
}
include!("literal_program.rs");
// Application components for trusted operations. No HTTP routes are created.
fn framework(from: &Syntax, target: &str, src: &str) -> Result<String, String> {
    let out: Syntax = match target {
        "spring" | "spring-boot" => [
            "service",
            "package migration;\nimport java.util.*;\n@org.springframework.stereotype.Service\npublic class Calculation {\n    public List<Integer> run() {\n        List<Integer> values = new ArrayList<>();",
            "        return values;\n    }\n}",
            "        int x = #;", "        x += #;", "        x -= #;", "        values.add(x);"
        ],
        "fastapi" => [
            "service",
            "from fastapi import FastAPI\n\ndef calculate() -> list[int]:\n    values = []",
            "    return values\n\napp = FastAPI(openapi_url=None, docs_url=None, redoc_url=None)\napp.state.calculate = calculate",
            "    x = #", "    x += #", "    x -= #", "    values.append(x)"
        ],
        "axum" | "poem" => [
            "service",
            "pub fn calculate() -> Vec<i32> {\n    let mut values = Vec::new();",
            "    values\n}",
            "    let mut x: i32 = #;", "    x += #;", "    x -= #;", "    values.push(x);"
        ],
        _ => return Err("unsupported framework".into())
    };
    let mut code = match convert(from, &out, src) {
        Ok(body) => body,
        Err(error) => {
            let text = literal_program(from[0], src).ok_or(error)?;
            let quoted = format!("\"{}\"", text.replace('"', "\\\"").replace('\n', "\\n"));
            let (head, line) = match target {
                "spring" | "spring-boot" => (
                    out[1].replace("Integer", "String"),
                    format!("        values.add({quoted});"),
                ),
                "fastapi" => (
                    out[1].replace("list[int]", "list[str]"),
                    format!("    values.append({quoted})"),
                ),
                _ => (
                    out[1].replace("Vec<i32>", "Vec<String>"),
                    format!("    values.push(String::from({quoted}));"),
                ),
            };
            format!("{head}\n{line}\n{}\n", out[2])
        }
    };
    let literal = code.starts_with("pub fn calculate() -> Vec<String>")
        || code.contains("public List<String> run()");
    let adapter = match target {
        "spring" => r#"
class Entry {
    public static void main(String[] args) {
        try (var context = new org.springframework.context.annotation.AnnotationConfigApplicationContext(Calculation.class)) {
            context.getBean(Calculation.class).run().forEach(System.out::println);
        }
    }
}
"#,
        "spring-boot" => r#"
@org.springframework.boot.SpringBootConfiguration
@org.springframework.boot.autoconfigure.EnableAutoConfiguration
@org.springframework.context.annotation.Import(Calculation.class)
class Entry {
    public static void main(String[] args) {
        var app = new org.springframework.boot.SpringApplication(Entry.class);
        app.setWebApplicationType(org.springframework.boot.WebApplicationType.NONE);
        app.setBannerMode(org.springframework.boot.Banner.Mode.OFF);
        app.setLogStartupInfo(false);
        try (var context = app.run(args)) {
            context.getBean(Calculation.class).run().forEach(System.out::println);
        }
    }
}
"#,
        "axum" => "\npub fn state() -> axum::extract::State<fn() -> Vec<i32>> {\n    axum::extract::State(calculate)\n}\n",
        "poem" => "\npub fn attach(route: poem::Route) -> impl poem::Endpoint {\n    use poem::EndpointExt;\n    route.data(calculate as fn() -> Vec<i32>)\n}\n",
        _ => ""
    };
    if literal {
        code.push_str(
            &adapter
                .replace("System.out::println", "System.out::print")
                .replace("fn() -> Vec<i32>", "fn() -> Vec<String>"),
        );
    } else {
        code.push_str(adapter);
    }
    Ok(code)
}

pub fn run(args: &[String]) -> Result<(), String> {
    let [from, to, path] = args else {
        return Err("pl2pl portable <from> <to> <file>".into());
    };
    let src = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let output = translate(from, to, &src)?;
    print!("{output}");
    Ok(())
}

pub(crate) fn translate(from: &str, to: &str, src: &str) -> Result<String, String> {
    #[cfg(pl2pl_rmojo)]
    if matches!(from, "javascript" | "typescript")
        && matches!(to, "spring" | "spring-boot" | "fastapi" | "axum" | "poem")
    {
        if let Some(result) = crate::self_rmojo::data_module(src, to) {
            return result;
        }
    }
    let output = if matches!(to, "spring" | "spring-boot" | "fastapi" | "axum" | "poem") {
        framework(language(from)?, to, src)?
    } else if from.starts_with("page-") || to.starts_with("page-") {
        page_bridge::convert(from, to, src)?
    } else if math_bridge::handles(from) || math_bridge::handles(to) {
        math_bridge::convert(from, to, src)?
    } else if memffi::handles(from) || memffi::handles(to) {
        memffi::convert(from, to, src)?
    } else if memport::handles(from) || memport::handles(to) {
        memport::convert(from, to, src)?
    } else if title_template(from).is_some()
        || title_template(to).is_some()
        || VIEWS.iter().any(|(k, _)| *k == from || *k == to)
    {
        view(from, to, src)?
    } else {
        convert(language(from)?, language(to)?, src)?
    };
    Ok(output)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn go_without_output_uses_the_variable_without_importing_fmt() {
        let py = language("python").unwrap();
        let go = language("go").unwrap();
        let input = "x = 5\nx += 1\n";
        let result = convert(py, go, input).unwrap();
        assert_eq!(
            result,
            "package main\nfunc main() {\nx := 5\nx += 1\n_ = x\n}\n"
        );
        assert_eq!(convert(go, py, &result).unwrap(), input);
    }

    #[test]
    fn legacy_case_and_bom() {
        let sample = "x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\n";
        for lang in ["cobol", "fortran", "pascal"] {
            let original = translate("python", lang, sample).unwrap();
            let alt = if lang == "cobol" {
                original.to_ascii_lowercase()
            } else {
                original.to_ascii_uppercase()
            };
            let input = format!("\u{feff}{}", alt.replace('\n', "\r\n"));
            assert_eq!(translate(lang, "python", &input).unwrap(), sample);
            for target in ["spring", "spring-boot", "fastapi", "axum", "poem"] {
                assert_eq!(
                    translate(lang, target, &input).unwrap(),
                    translate(lang, target, &original).unwrap()
                );
            }
        }
        for sample in ["x = 999999999\nx += 1\n", "x = 0\nx -= 999999999\nx -= 1\n"] {
            for target in ["spring", "spring-boot", "fastapi", "axum", "poem"] {
                assert!(translate("python", target, sample).is_err());
            }
        }
    }
    #[test]
    fn all_pairs() {
        let src = "x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\n";
        for a in LANGS {
            let input = convert(language("python").unwrap(), a, src).unwrap();
            for b in LANGS {
                let output = convert(a, b, &input).unwrap();
                assert_eq!(
                    convert(b, language("python").unwrap(), &output).unwrap(),
                    src
                );
            }
        }
    }
    #[test]
    fn gleam_edges() {
        let py = language("python").unwrap();
        let g = language("gleam").unwrap();
        for input in [
            "x = 0\nx -= 999999999\n",
            "x = 999999999\nprint(x)\nx -= 1\n",
        ] {
            let code = convert(py, g, input).unwrap();
            assert_eq!(convert(g, py, &code).unwrap(), input);
            assert!(convert(g, py, &code.replace("let _ = x", "unknown()")).is_err());
        }
        for input in ["x = 0\nx -= 999999999\nx -= 1", "x = 999999999\nx += 1"] {
            assert!(convert(py, g, input).is_err());
        }
    }
    #[test]
    fn added_language_round_trips() {
        let src = "x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\n";
        let added = ["go", "kotlin", "swift", "dart", "scala"];
        for from in added {
            for to in added {
                let a = convert(language("python").unwrap(), language(from).unwrap(), src).unwrap();
                let b = convert(language(from).unwrap(), language(to).unwrap(), &a).unwrap();
                assert_eq!(
                    convert(language(to).unwrap(), language("python").unwrap(), &b).unwrap(),
                    src,
                    "{from} -> {to}"
                );
            }
        }
    }
    #[test]
    fn title_round_trips() {
        for &(a, input) in TITLES {
            for &(b, expected) in TITLES {
                let code = view(a, b, &input.replace('\n', "\r\n")).unwrap();
                assert_eq!(code.trim(), expected);
                assert_eq!(view(b, a, &code).unwrap().trim(), input);
            }
            assert!(view(a, "html", input).is_err());
            assert!(view(a, "django", &format!("{input}<script/>")).is_err());
        }
        for (key, raw) in [
            ("ejs", "<h1><%- title %></h1>"),
            ("handlebars", "<h1>{{{title}}}</h1>"),
            ("blade", "<h1>{!! $title !!}</h1>"),
            ("jinja2", "<h1>{{ title|safe }}</h1>"),
            ("pug", "h1!= title"),
        ] {
            assert!(view(key, "react", raw).is_err());
        }
    }
    #[test]
    fn views() {
        let input = "<h1>東京 2026</h1>\n";
        for (a, _) in VIEWS {
            for (b, _) in VIEWS {
                let first = view("html", a, input).unwrap();
                let second = view(a, b, &first).unwrap();
                assert_eq!(view(b, "html", &second).unwrap(), input);
            }
        }
        for invalid in [
            "<h1>{user}</h1>",
            "<h1>#{cmd}</h1>",
            "<h1><b>X</b></h1>",
            "<h1>X</h1><script/>",
        ] {
            assert!(view("html", "phoenix", invalid).is_err());
        }
    }
    #[test]
    fn js_comments_keep_line_numbers() {
        for (lang, decl) in [
            ("javascript", "let x = 2"),
            ("typescript", "let x: number = 2"),
        ] {
            let input = format!("// header\r\n{decl} // init\r\nx += 3;\nconsole.log(x) // result");
            assert_eq!(
                translate(lang, "python", &input).unwrap(),
                "x = 2\nx += 3\nprint(x)\n"
            );
            let bad = format!("// header\n{decl}\nimport foo from 'foo';");
            assert!(translate(lang, "python", &bad)
                .unwrap_err()
                .contains("Line 3:"));
            assert!(translate(lang, "python", "// empty").is_err());
        }
    }
    #[test]
    fn reject() {
        for s in [
            "",
            "x = 01",
            "print(x)",
            "x = 1\nunknown()",
            "x = 999999999\nx += 1",
            "x = 1\nx = 2",
        ] {
            assert!(convert(language("python").unwrap(), &LANGS[1], s).is_err());
        }
    }
}
