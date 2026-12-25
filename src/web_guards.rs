// Translate a deliberately small predicate grammar. Callers supply numeric
// property values and truth flags (0/1); no JS source is ever evaluated.
fn web_guards(src: &str, target: &str) -> Option<Value> {
    let py = target == "fastapi";
    #[cfg(not(pl2pl_rmojo))]
    let java = matches!(target, "spring" | "spring-boot");
    let atom = r"(?:[a-zA-Z_]\w*(?:\.[a-zA-Z_]\w*)*|0|[1-9][0-9]{0,8})";
    let term = Regex::new(&format!(r"^(!?)({atom})(?:\s*(>=|<=|>|<)\s*({atom}))?$")).ok()?;
    let mut methods = String::new();
    let mut rules = vec![];
    for (i, line) in src.lines().enumerate() {
        let Some(tail) = line.trim().strip_prefix("if (") else {
            continue;
        };
        let Some((condition, body)) = tail.split_once(')') else {
            continue;
        };
        if condition.len() > 240 || !body.starts_with(' ') {
            continue;
        }
        let mut names = Vec::<String>::new();
        let mut operand = |s: &str| {
            if s.parse::<u32>().is_ok() {
                return s.to_owned();
            }
            let k = names.iter().position(|n| n == s).unwrap_or_else(|| {
                names.push(s.into());
                names.len() - 1
            });
            format!("v[{k}]")
        };
        let expr = condition
            .split("||")
            .map(|group| {
                group
                    .split("&&")
                    .map(|part| {
                        let c = term.captures(part.trim())?;
                        let a = operand(&c[2]);
                        let test = if let Some(op) = c.get(3) {
                            if !c[1].is_empty() {
                                return None;
                            }
                            format!("{a} {} {}", op.as_str(), operand(&c[4]))
                        } else {
                            format!("{a} {} 0", if c[1].is_empty() { "!=" } else { "==" })
                        };
                        Some(test)
                    })
                    .collect::<Option<Vec<_>>>()
                    .map(|g| g.join(if py { " and " } else { " && " }))
            })
            .collect::<Option<Vec<_>>>();
        let Some(groups) = expr else { continue };
        if names.is_empty() {
            continue;
        }
        let expr = groups.join(if py { " or " } else { " || " });
        let name = format!("guard_{}", i + 1);
        #[cfg(pl2pl_rmojo)]
        let code = crate::self_rmojo::guard(target, &name, &expr).ok()?;
        #[cfg(not(pl2pl_rmojo))]
        let code = if java {
            format!("    public boolean {name}(long[] v) {{ return {expr}; }}\n")
        } else if py {
            format!("    def {name}(self, v: list[int]) -> bool:\n        return {expr}\n")
        } else {
            format!("    pub fn {name}(&self, v: &[i64]) -> bool {{ {expr} }}\n")
        };
        methods.push_str(&code);
        rules.push(json!({"line":i+1,"condition":condition,"inputs":names,"method":name}));
        if rules.len() == 32 {
            break;
        }
    }
    if rules.is_empty() {
        return None;
    }
    let code=match target {
        "spring" | "spring-boot" => format!("package migration;\n@org.springframework.stereotype.Service\npublic class Guards {{\n{methods}}}\n"),
        "fastapi"=>format!("from fastapi import FastAPI\nclass Guards:\n{methods}\napp = FastAPI(openapi_url=None, docs_url=None, redoc_url=None)\napp.state.guards = Guards()\n"),
        "axum"=>format!("#[derive(Clone)]\npub struct Guards;\nimpl Guards {{\n{methods}}}\npub fn state() -> axum::extract::State<Guards> {{ axum::extract::State(Guards) }}\n"),
        "poem"=>format!("#[derive(Clone)]\npub struct Guards;\nimpl Guards {{\n{methods}}}\npub fn attach(route: poem::Route) -> impl poem::Endpoint {{ use poem::EndpointExt; route.data(Guards) }}\n"),
        _=>return None
    };
    Some(json!({"rules":rules,"code":code}))
}
#[test]
fn predicate_subset() {
    let s="if (page > 1 && !rows.length) return;\nif (n < 64 || n > LIMIT) return;\nif (f()) return;\nif (!sameOrigin) return;\nif (x + 2) return;";
    for t in ["spring", "spring-boot", "fastapi", "axum", "poem"] {
        let v = web_guards(s, t).unwrap();
        assert_eq!(v["rules"].as_array().unwrap().len(), 3);
        assert_eq!(v["rules"][0]["inputs"], json!(["page", "rows.length"]));
        assert_eq!(v["rules"][1]["inputs"], json!(["n", "LIMIT"]));
        assert!(v["code"].as_str().unwrap().contains("v[0] > 1"));
        assert!(!v["code"].as_str().unwrap().contains("f()"));
    }
}
// Attach external test results only to the exact generated fragments tested.
fn record_guard_checks(path: &str) -> Result<()> {
    let proof: Value = serde_json::from_slice(&fs::read(path)?)?;
    let id = proof["id"].as_str().ok_or("missing proof id")?;
    let checks = proof["checks"].as_array().ok_or("checks")?;
    if checks.is_empty() || proof["scope"] != "numeric predicates only" {
        return Err("invalid guard report".into());
    }
    let db = aruaru_core::PersistentStore::open(".pl2pl-db")?;
    let mut batch = None;
    for (_, fields) in db.scan_table("github_matrix")? {
        if fields[0] == id {
            batch = Some(serde_json::from_str::<Value>(&fields[1])?);
            break;
        }
    }
    drop(db);
    let mut batch = batch.ok_or("unknown batch")?;
    let rows = batch["results"].as_array_mut().ok_or("results")?;
    let mut seen = std::collections::HashSet::new();
    for c in checks {
        let key = (
            c["path"].as_str().ok_or("path")?,
            c["target"].as_str().ok_or("target")?,
        );
        if !seen.insert(key) {
            return Err("duplicate guard proof".into());
        }
        let mut matches = rows
            .iter_mut()
            .filter(|r| r["path"] == key.0 && r["target"] == key.1);
        let row = matches.next().ok_or("unknown guard")?;
        if matches.next().is_some()
            || !c["code"].is_string()
            || row["guards"]["code"] != c["code"]
            || !row["guards"]["rules"]
                .as_array()
                .ok_or("missing rules")?
                .iter()
                .any(|r| r["condition"] == c["condition"])
            || c["passed"].as_u64().unwrap_or(0) == 0
        {
            return Err("stale or ambiguous guard proof".into());
        }
        row["guards"]["checked"] = json!({"passed":c["passed"],"condition":c["condition"]});
    }
    save(Path::new("."), "github_matrix", id, &batch)?;
    matrix_report()
}
