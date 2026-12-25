// Re-run stored source as data. Results are stored separately from original runs.
fn regress() -> Result<()> {
    use sha2::{Digest, Sha256};
    use std::{
        collections::BTreeMap,
        time::{SystemTime, UNIX_EPOCH},
    };
    struct Case {
        source: String,
        first: String,
        initial: bool,
        last_good: Option<String>,
        verified: Option<String>,
    }
    let db = aruaru_core::PersistentStore::open(".pl2pl-db")?;
    let mut batches = db.scan_table("github_matrix")?;
    drop(db);
    batches.sort_by(|a, b| a.1[0].cmp(&b.1[0]));
    let mut cases = BTreeMap::new();
    for (_, fields) in batches {
        let v: Value = serde_json::from_str(&fields[1])?;
        let Some(inputs) = v["inputs"].as_array() else {
            continue;
        };
        for item in v["results"].as_array().ok_or("missing results")? {
            let Some(file) = inputs.iter().find(|f| {
                f["path"] == item["path"]
                    && f["lang"] == item["lang"]
                    && f["nameWithOwner"] == item["repo"]
            }) else {
                return Err("missing input".into());
            };
            let source = file["src"].as_str().ok_or("missing source")?;
            let key = (
                item["repo"].as_str().ok_or("repo")?.to_string(),
                file["commit"].as_str().unwrap_or("").to_owned(),
                item["path"].as_str().ok_or("path")?.to_string(),
                item["lang"].as_str().ok_or("language")?.to_string(),
                item["target"].as_str().ok_or("target")?.to_string(),
                Sha256::digest(source.as_bytes())
                    .iter()
                    .map(|b| format!("{b:02x}"))
                    .collect::<String>(),
            );
            let case = cases.entry(key).or_insert_with(|| Case {
                source: source.to_owned(),
                first: fields[0].clone(),
                initial: item["generated"].is_string(),
                last_good: None,
                verified: None,
            });
            if let Some(code) = item["generated"].as_str() {
                case.last_good = Some(code.to_owned());
                if item["execution"] == "matched" {
                    case.verified = Some(code.to_owned())
                }
            }
        }
    }
    if cases.is_empty() {
        return Err("No recorded inputs in this directory".into());
    }
    let mut rows = vec![];
    let (mut added, mut lost, mut changed, mut ok, mut verified) = (0, 0, 0, 0, 0);
    for ((repo, commit, path, lang, target, hash), case) in cases {
        let result = crate::portable::translate(&lang, &target, &case.source);
        let generated = result.as_ref().ok();
        let baseline = case.verified.as_ref().or(case.last_good.as_ref());
        let state = regression_state(
            case.initial,
            baseline.map(String::as_str),
            generated.map(String::as_str),
        );
        if !case.initial && generated.is_some() {
            added += 1
        }
        if state == "regressed" {
            lost += 1
        }
        if state == "changed" {
            changed += 1
        }
        if generated.is_some() {
            ok += 1
        }
        let same = case.verified.is_some() && case.verified.as_ref() == generated;
        if same {
            verified += 1
        }
        rows.push(json!({"repo":repo,"commit":commit,"path":path,"lang":lang,"target":target,"sha256":hash,"first":case.first,"state":state,"previous_execution_same_code":same,"error":result.err()}));
    }
    let id = SystemTime::now()
        .duration_since(UNIX_EPOCH)?
        .as_millis()
        .to_string();
    let summary = json!({"id":id,"total":rows.len(),"generated":ok,"added_since_first":added,"regressed":lost,"changed":changed,"same_as_verified":verified});
    let report = json!({"summary":summary,"rows":rows});
    save(Path::new("."), "github_regressions", &id, &report)?;
    let data = serde_json::to_string(&report)?.replace('<', "\\u003c");
    fs::write(
        "regression.html",
        include_str!("regression.html").replace("/*REPORT*/", &data),
    )?;
    println!("{summary}");
    if lost > 0 {
        return Err("Previously generated files no longer convert".into());
    }
    Ok(())
}
fn regression_state(initial: bool, previous: Option<&str>, current: Option<&str>) -> &'static str {
    match (previous, current) {
        (Some(_), None) => "regressed",
        (None, None) => "unsupported",
        (Some(a), Some(b)) if a != b => "changed",
        (_, Some(_)) if !initial => "new",
        _ => "stable",
    }
}
#[test]
fn replay_distinguishes_changes() {
    assert_eq!(regression_state(false, None, Some("a")), "new");
    assert_eq!(regression_state(false, Some("a"), None), "regressed");
    assert_eq!(regression_state(true, Some("a"), Some("b")), "changed");
    assert_eq!(regression_state(true, Some("a"), Some("a")), "stable");
    assert_eq!(regression_state(false, None, None), "unsupported");
}
