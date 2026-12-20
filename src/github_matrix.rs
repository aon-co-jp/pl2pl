// Isolated decimal initializers are probes, never evidence of whole-file support.
fn initializer(lang: &str, src: &str) -> Option<(usize, String)> {
    let pattern = match lang {
        "c" | "cpp" => r"^\s*int\s+[a-zA-Z_]\w*\s*=\s*(0|[1-9]\d{0,8})\s*;\s*$",
        "php" => r"^\s*\$\w+\s*=\s*(0|[1-9]\d{0,8})\s*;\s*$",
        "perl" => r"^\s*(?:my\s+)?\$\w+\s*=\s*(0|[1-9]\d{0,8})\s*;\s*$",
        "pascal" => r"^\s*[a-zA-Z]\w*\s*:=\s*(0|[1-9]\d{0,8})\s*;\s*$",
        "fortran" => r"^\s*[a-zA-Z]\w*\s*=\s*(0|[1-9]\d{0,8})\s*$",
        "cobol" => r"(?i)^\s*MOVE\s+(0|[1-9]\d{0,8})\s+TO\s+[\w-]+\.?\s*$",
        _ => return None,
    };
    let re = Regex::new(pattern).ok()?;
    src.lines().enumerate().find_map(|(i, line)| {
        Some((
            i + 1,
            re.captures(line)?[1].parse::<u32>().ok()?.to_string(),
        ))
    })
}
fn matrix(path: &str, checked: bool) -> Result<()> {
    use crate::portable::translate;
    let mut batch: Value = serde_json::from_slice(&fs::read(path)?)?;
    let id = batch["id"].as_str().ok_or("id")?.to_owned();
    let mut results = vec![];
    let mut passed = 0;
    let mut probes = 0;
    for file in batch["inputs"].as_array().ok_or("inputs")? {
        let lang = file["lang"].as_str().ok_or("language")?;
        let src = file["src"].as_str().ok_or("source")?;
        let probe = initializer(lang, src);
        for target in ["spring", "spring-boot", "fastapi", "axum", "poem"] {
            let mut row = json!({"repo":file["nameWithOwner"],"path":file["path"],"lang":lang,"target":target,"compile":"???","execution":"???"});
            match translate(lang, target, src) {
                Ok(code) => {
                    if checked {
                        let tag = format!("{lang}_{}", target.replace('-', "_"));
                        let proof = &batch["checks"][&tag];
                        if proof["code"].as_str() != Some(code.as_str()) {
                            return Err(format!("stale verification: {tag}").into());
                        }
                        let expected = proof["expected"].as_str().ok_or("missing reference")?;
                        let actual = proof["actual"].as_str().ok_or("missing output")?;
                        row["compile"] = json!(if target == "fastapi" {
                            "import OK"
                        } else {
                            "OK"
                        });
                        row["execution"] = json!(if expected == actual {
                            "matched"
                        } else {
                            "mismatch"
                        });
                    }
                    passed += 1;
                    row["generated"] = json!(code);
                }
                Err(e) => {
                    row["unsupported"] = json!(e);
                    if let Some((line, n)) = &probe {
                        let seed = format!("x = {n}\nprint(x)\n");
                        let normalized = translate("python", lang, &seed)?;
                        let output = translate(lang, target, &normalized)?;
                        let equal = output == translate("python", target, &seed)?;
                        if equal {
                            probes += 1
                        }
                        row["isolated_initializer"] =
                            json!({"line":line,"value":n,"generated":output,"matched":equal});
                    }
                }
            }
            results.push(row);
        }
    }
    let summary = json!({"attempts":results.len(),"whole_generated":passed,"isolated_matches":probes,"missing_languages":batch["errors"]});
    batch["results"] = Value::Array(results);
    batch["summary"] = summary.clone();
    save(Path::new("."), "github_matrix", &id, &batch)?;
    matrix_report()?;
    println!("{summary}");
    Ok(())
}
fn matrix_report() -> Result<()> {
    let db = aruaru_core::PersistentStore::open(".pl2pl-db")?;
    let mut history = vec![];
    for (_, fields) in db.scan_table("github_matrix")? {
        let v: Value = serde_json::from_str(&fields[1])?;
        let mut detail = vec![];
        for item in v["results"].as_array().ok_or("results")? {
            let file = v["inputs"]
                .as_array()
                .ok_or("inputs")?
                .iter()
                .find(|f| f["nameWithOwner"] == item["repo"] && f["lang"] == item["lang"])
                .ok_or("source")?;
            detail.push(json!([
                item["repo"],
                file["stargazerCount"],
                file["commit"],
                item["path"],
                item["lang"],
                item["target"],
                item["generated"].is_string(),
                item["unsupported"],
                item["isolated_initializer"]["matched"],
                item["isolated_initializer"]["line"],
                item["compile"],
                item["execution"]
            ]));
        }
        history.push(json!({"id":v["id"],"rows":detail,"errors":v["errors"]}));
    }
    history.sort_by(|a, b| b["id"].as_str().cmp(&a["id"].as_str()));
    let data = serde_json::to_string(&history)?.replace('<', "\\u003c");
    let html = include_str!("matrix_report.html").replace("/*HISTORY*/", &data);
    fs::write("results.html", html)?;
    Ok(())
}
#[cfg(test)]
mod matrix_tests {
    use super::*;
    #[test]
    fn avoid_partial_matches() {
        assert_eq!(
            initializer("php", "<?php\n$price = 123;"),
            Some((2, "123".to_string()))
        );
        for s in ["$x = 1 + 2;", "$x = 010;", "$x = 1000000000;", "// $x = 5;"] {
            assert!(initializer("php", s).is_none())
        }
    }
}
