fn check(lang: &str, target: &str) -> Result<(), String> {
    let reference = "x = 5\nx += 37\nprint(x)\nx -= 50\nprint(x)\n";
    let source = translate("python", lang, reference)?;
    if translate(lang, "python", &source)? != reference {
        return Err("source round trip failed".into());
    }
    let code = translate(lang, target, &source)?;
    let (integration, ops) = match target {
        "spring" => (
            "AnnotationConfigApplicationContext",
            [
                "int x = 5;",
                "x += 37;",
                "values.add(x);",
                "x -= 50;",
                "values.add(x);",
            ],
        ),
        "spring-boot" => (
            "SpringApplication",
            [
                "int x = 5;",
                "x += 37;",
                "values.add(x);",
                "x -= 50;",
                "values.add(x);",
            ],
        ),
        "fastapi" => (
            "app.state.calculate",
            [
                "x = 5",
                "x += 37",
                "values.append(x)",
                "x -= 50",
                "values.append(x)",
            ],
        ),
        "axum" | "poem" => (
            if target == "axum" {
                "axum::extract::State"
            } else {
                "poem::Route"
            },
            [
                "let mut x: i32 = 5;",
                "x += 37;",
                "values.push(x);",
                "x -= 50;",
                "values.push(x);",
            ],
        ),
        _ => return Err("invalid target".into()),
    };
    if !code.contains(integration) {
        return Err("missing framework binding".into());
    }
    let mut lines = code.lines().map(str::trim);
    for op in ops {
        if !lines.any(|l| l == op) {
            return Err(format!("missing or out of order: {op}"));
        }
    }
    if translate(lang, target, &format!("{source}\nUNSUPPORTED\n")).is_ok() {
        return Err("invalid input accepted".into());
    }
    Ok(())
}
