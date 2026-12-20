// Recognize a complete, single-output program. Never treat unknown statements as comments.
fn literal_program(lang: &str, src: &str) -> Option<String> {
    let source = src.replace("\r\n", "\n");
    let mut src = source.trim();
    let quote = if matches!(lang, "c" | "cpp" | "perl") {
        '"'
    } else {
        '\''
    };
    if matches!(lang, "c" | "cpp") {
        let (header, rest) = src.split_once('\n')?;
        let expected = if lang == "c" {
            "<stdio.h>"
        } else {
            "<iostream>"
        };
        if header.strip_prefix("#include")?.trim() != expected {
            return None;
        }
        src = rest.trim();
    }
    if lang == "perl" {
        src = src.strip_prefix("#!/usr/bin/perl\n").unwrap_or(src).trim()
    }
    let (head, tail) = src.split_once(quote)?;
    let (body, after) = tail.split_once(quote)?;
    if body.chars().any(char::is_control) {
        return None;
    }
    let normalize = |s: &str| s.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
    let h = normalize(head);
    let t = normalize(after);
    let compact = |s: &str| {
        s.replace(" (", "(")
            .replace("( ", "(")
            .replace(" )", ")")
            .replace(" {", "{")
            .replace("{ ", "{")
            .replace(" ;", ";")
            .replace("; ", ";")
            .replace(" }", "}")
            .replace(" <<", "<<")
            .replace("<< ", "<<")
    };
    let (prefix, suffix) = match lang {
        "c" if matches!(
            compact(&h).as_str(),
            "int main(void){printf(" | "int main(){printf("
        ) && matches!(compact(&t).as_str(), ");}" | ");return 0;}")
            && !body.contains('%') =>
        {
            ("", "")
        }
        "cpp"
            if compact(&h) == "int main(){std::cout<<"
                && matches!(
                    compact(&t).as_str(),
                    "<<std::endl;}" | "<<std::endl;return 0;}"
                ) =>
        {
            ("", "\n")
        }
        "php" if h == "<?php echo" && t == ";" => ("", ""),
        "perl" if h == "print" && t == ";" && !body.contains(['$', '@']) => ("", ""),
        "fortran"
            if h.replace(' ', "").eq_ignore_ascii_case("print*,")
                && after.trim_start_matches([' ', '\t']).starts_with('\n')
                && t.eq_ignore_ascii_case("end") =>
        {
            (" ", "\n")
        }
        "pascal" if t.eq_ignore_ascii_case("); end.") || t.eq_ignore_ascii_case(");end.") => {
            let lower = h.to_ascii_lowercase();
            let name = lower
                .strip_prefix("program ")?
                .strip_suffix("; begin writeln(")?;
            if !program_name(name.strip_suffix("(output)").unwrap_or(name)) {
                return None;
            }
            ("", "\n")
        }
        "cobol" if t.eq_ignore_ascii_case("end-display. stop run.") => {
            let lower = h.to_ascii_lowercase();
            let rest = lower.strip_prefix("identification division. program-id. ")?;
            let (name, verb) = rest.split_once(". procedure division. ")?;
            if !program_name(name) || !matches!(verb, "main. display" | "display") {
                return None;
            }
            ("", "\n")
        }
        _ => return None,
    };
    let (body, suffix) = if matches!(lang, "c" | "perl") && body.ends_with("\\n") {
        (&body[..body.len() - 2], "\n")
    } else {
        (body, suffix)
    };
    if body.contains('\\') {
        return None;
    }
    Some(format!("{prefix}{body}{suffix}"))
}
fn program_name(s: &str) -> bool {
    s.starts_with(|c: char| c.is_ascii_alphabetic())
        && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
}
#[cfg(test)]
mod literal_tests {
    use super::*;
    #[test]
    fn complete_only() {
        assert_eq!(
            literal_program("php", "<?php echo '日本語';").unwrap(),
            "日本語"
        );
        assert_eq!(
            literal_program("fortran", "PRINT *, 'Keep Case'\r\nEND").unwrap(),
            " Keep Case\n"
        );
        for input in [
            "print \"$value\";",
            "print \"ok\"; exit;",
            "print \"@list\";",
        ] {
            assert!(literal_program("perl", input).is_none())
        }
        assert!(literal_program("c", "#include <stdio.h>\nint main(){printf(\"%d\");}").is_none());
    }
}
