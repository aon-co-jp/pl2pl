//! Strict line-oriented calculator subset. Reject unknown statements atomically.
type Syntax = [&'static str; 7];
const LANGS:&[Syntax]=&[
["c","#include <stdio.h>\nint main(void) {","return 0;\n}","int x = #;","x += #;","x -= #;",r#"printf("%d\n", x);"#],
["cpp","#include <iostream>\nint main() {","return 0;\n}","int x = #;","x += #;","x -= #;",r#"std::cout << x << '\n';"#],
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
fn number(pattern: &str, line: &str) -> Option<i32> {
    let (a, b) = pattern.split_once('#')?;
    let raw = line.strip_prefix(a)?.strip_suffix(b)?;
    let n = raw.parse::<i32>().ok()?;
    ((0..=999_999_999).contains(&n) && raw == n.to_string()).then_some(n)
}
fn convert(from: &Syntax, to: &Syntax, src: &str) -> Result<String, String> {
    let mut lines = src
        .lines()
        .enumerate()
        .map(|(i, s)| (i + 1, s.trim()))
        .filter(|(_, s)| !s.is_empty())
        .collect::<Vec<_>>()
        .into_iter();
    // A calculation without output must not import fmt or leave x unused.
    let quiet_go = from[0] == "go" && !src.lines().any(|line| line.trim() == from[6]);
    let header = if quiet_go { "package main\nfunc main() {" } else { from[1] };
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
    let mut printed = false;
    let mut out = Vec::new();
    if !to[1].is_empty() {
        out.push(to[1].to_string());
    }
    let mut value = None;
    for (i, line) in lines {
        let error =
            || format!("Line {i}: unsupported statement or out of range / 未対応の文または範囲外");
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
    let template = |key: &str| {
        VIEWS
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, s)| *s)
            .ok_or_else(|| format!("Unknown component format: {key}"))
    };
    let (head, tail) = template(from)?.split_once('@').unwrap();
    let normalized = src.replace("\r\n", "\n");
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
pub fn run(args: &[String]) -> Result<(), String> {
    let [from, to, path] = args else {
        return Err("pl2pl portable <from> <to> <file>".into());
    };
    let src = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    let output = if VIEWS.iter().any(|(k, _)| k == from || k == to) {
        view(from, to, &src)?
    } else {
        convert(language(from)?, language(to)?, &src)?
    };
    print!("{output}");
    Ok(())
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
        assert_eq!(result, "package main\nfunc main() {\nx := 5\nx += 1\n_ = x\n}\n");
        assert_eq!(convert(go, py, &result).unwrap(), input);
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
        for input in ["x = 0\nx -= 999999999\n", "x = 999999999\nprint(x)\nx -= 1\n"] {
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
