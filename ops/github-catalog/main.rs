use aruaru_core::{ColumnType, PersistentStore};
use serde_json::{json, Value};
use std::{env, fs};
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    assert!(args.len() >= 2, "DB OUTPUT [CATALOG ...]");
    let table = "github_rankings";
    let db = PersistentStore::open(&args[0])?;
    db.save_schema(
        table,
        &[
            ("search".into(), ColumnType::Text),
            ("results".into(), ColumnType::Text),
        ],
    )?;
    for f in &args[2..] {
        let v: Value = serde_json::from_slice(&fs::read(f)?)?;
        let key = format!(
            "{} {}",
            v["category"].as_str().ok_or("category")?,
            v["term"].as_str().ok_or("term")?
        );
        let rows = v["items"].as_array().ok_or("items")?;
        if rows.is_empty()
            || rows.iter().any(|r| {
                r["stargazerCount"].as_u64().is_none() || r["nameWithOwner"].as_str().is_none()
            })
        {
            return Err("invalid ranking".into());
        }
        db.save_row(table, key.as_bytes(), &[key.clone(), v.to_string()])?;
    }
    db.persist()?;
    let mut result = vec![];
    for (_, row) in db.scan_table(table)? {
        let v: Value = serde_json::from_str(&row[1])?;
        for r in v["items"].as_array().ok_or("items")? {
            result.push(json!({"category":v["category"],"term":v["term"],"repo":r["nameWithOwner"],"download":r["download"],"stars":r["stargazerCount"],"language":r["primaryLanguage"]["name"],"license":r["licenseInfo"]["spdxId"]}));
        }
    }
    result.sort_by_key(|r| std::cmp::Reverse(r["stars"].as_u64()));
    if result.is_empty() {
        return Err("empty catalog".into());
    }
    println!("{} records", result.len());
    fs::write(&args[1], serde_json::to_string(&result)?)?;
    Ok(())
}
