use regex::Regex;
use serde_json::{json, Value};
use std::{fs, path::Path, process::Command};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
fn output(c: &mut Command) -> Result<String> {
    let r = c.output()?;
    if !r.status.success() {
        return Err(String::from_utf8_lossy(&r.stderr).into_owned().into());
    }
    Ok(String::from_utf8(r.stdout)?)
}
fn search(category: &str, term: &str, path: &Path) -> Result<()> {
    let (label, topic) = match category {
        "web" | "ウェブ" => ("Web / ウェブ", "website"),
        "mobile" | "スマホ" => ("Mobile / スマホ", "mobile-app"),
        "android" | "Android" => ("Android / アンドロイド", "android-app"),
        "ios" | "iOS" => ("iOS / アイフォン", "ios-app"),
        "ecommerce" => ("E-commerce / 通販サイト", "ecommerce"),
        "blog" => ("Blog / ブログ", "blog"),
        "portfolio" => ("Portfolio / ポートフォリオ", "portfolio"),
        "booking" => ("Booking / 予約管理", "booking"),
        "education" => ("Education / 教育", "education"),
        "game" => ("Games / ゲーム", "game"),
        "business" => ("Business / 業務システム", "business"),
        "developer-tools" => ("Developer tools / 開発ツール", "developer-tools"),
        "calendar" => ("Calendar / カレンダー", "calendar"),
        "chat" => ("Chat / チャット", "chat"),
        _ => return Err("unknown category / 未対応のカテゴリです".into()),
    };
    let query="query($q:String!){search(query:$q,type:REPOSITORY,first:30){nodes{... on Repository{nameWithOwner stargazerCount primaryLanguage{name} licenseInfo{spdxId}}}}}";
    let raw = output(Command::new("gh").args([
        "api",
        "graphql",
        "--hostname",
        "github.com",
        "-f",
        &format!("query={query}"),
        "-f",
        &format!("q={term} topic:{topic} is:public archived:false fork:false sort:stars-desc"),
    ]))?;
    let v: Value = serde_json::from_str(&raw)?;
    let mut rows = v["data"]["search"]["nodes"]
        .as_array()
        .ok_or("search failed")?
        .clone();
    rows.sort_by_key(|r| std::cmp::Reverse(r["stargazerCount"].as_u64()));
    if rows.is_empty() {
        return Err("No matches / 該当なし".into());
    }
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .and_then(|f| {
            serde_json::to_writer_pretty(f, &json!({"category":label,"term":term,"items":rows}))?;
            Ok(())
        })?;
    save(
        path.parent().unwrap_or(Path::new(".")),
        "github_rankings",
        &format!("{label} {term}"),
        &json!({"category":label,"term":term,"items":rows}),
    )?;
    println!("{label} | Rank / 順位 | Stars / 星 | Repository / リポジトリ | Language / 言語 | License / ライセンス");
    for (i, r) in rows.iter().enumerate() {
        println!(
            "{}  ★{}  {}  {}  {}",
            i + 1,
            r["stargazerCount"],
            r["nameWithOwner"],
            r["primaryLanguage"]["name"],
            r["licenseInfo"]["spdxId"]
        );
    }
    Ok(())
}
fn render(target: &str, items: &[Value]) -> Result<(&'static str, String)> {
    let data = serde_json::to_string(&items.iter().map(|r| &r["text"]).collect::<Vec<_>>())?
        .replace('<', "\\u003c");
    Ok(match target{
 "react"=>("Screen.jsx",format!("import React from 'react';\nconst labels = {data};\nexport default function Screen() {{ return <main>{{labels.map((text,i)=><p key={{i}}>{{text}}</p>)}}</main> }}\n")),
 "vue"=>("Screen.vue",format!("<script setup lang=\"ts\">\nconst labels: string[] = {data};\n</script>\n<template><main><p v-for=\"(text,i) in labels\" :key=\"i\">{{{{ text }}}}</p></main></template>\n")),
 "flutter"=>("screen.dart",format!("import 'package:flutter/material.dart';\nconst labels = <String>{};\nWidget screen() => ListView(children: [for (final label in labels) Text(label)]);\n",data.replace('$',"\\$"))),
 _=>return Err("target: react | vue | flutter".into())
 })
}
fn convert(repo: &Path, target: &str, dest: &Path, source: Value) -> Result<()> {
    let git = |args: &[&str]| output(Command::new("git").arg("-C").arg(repo).args(args));
    let sha = git(&["rev-parse", "HEAD"])?;
    let tree = git(&["ls-tree", "-rlz", "HEAD"])?;
    let markup = Regex::new(
        r#"(?i)<(h[1-6]|p|div|span|li|a|title|button|label|Text|string)\b[^>]*>([^<>{}&$\\\r\n]{1,200})</([a-zA-Z0-9]+)>"#,
    )?;
    let literal = Regex::new(
        r#"\b(?:Text|TextView|title: Text)\s*\(\s*(?:text\s*=\s*)?["']([^"'\\$\r\n]{1,200})["']\s*\)"#,
    )?;
    let interface = Regex::new(r#"(?:title|text|placeholder)="([^"<>&]{1,200})""#)?;
    use std::io::{BufRead, BufReader, Read, Write};
    use std::process::Stdio;
    let mut batch = Command::new("git")
        .arg("-C")
        .arg(repo)
        .args(["cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()?;
    let mut input = batch.stdin.take().unwrap();
    let mut reader = BufReader::new(batch.stdout.take().unwrap());
    let mut items = vec![];
    let mut scanned = 0;
    let mut skipped = 0;
    for entry in tree.split_terminator('\0') {
        let Some((meta, path)) = entry.split_once('\t') else {
            continue;
        };
        if path
            .split('/')
            .any(|d| d.starts_with("values-") && !matches!(d, "values-ja" | "values-en"))
        {
            skipped += 1;
            continue;
        }
        let fields: Vec<_> = meta.split_whitespace().collect();
        let ext = path.rsplit('.').next().unwrap_or("");
        if !meta.starts_with("100")
            || !matches!(
                ext,
                "storyboard"
                    | "xib"
                    | "html"
                    | "htm"
                    | "vue"
                    | "js"
                    | "jsx"
                    | "tsx"
                    | "xml"
                    | "dart"
                    | "swift"
                    | "kt"
            )
        {
            continue;
        }
        if scanned >= 300
            || fields[3].parse::<usize>()? > 500000
            || path
                .split('/')
                .any(|x| matches!(x, "node_modules" | "vendor" | "build" | "dist"))
        {
            skipped += 1;
            continue;
        }
        writeln!(input, "{}", fields[2])?;
        let mut header = String::new();
        reader.read_line(&mut header)?;
        if header.trim() != format!("{} blob {}", fields[2], fields[3]) {
            return Err("unexpected Git object".into());
        }
        let mut bytes = vec![0; fields[3].parse::<usize>()? + 1];
        reader.read_exact(&mut bytes)?;
        if bytes.pop() != Some(b'\n') {
            return Err("invalid Git response".into());
        }
        let raw = match String::from_utf8(bytes) {
            Ok(s) => s,
            Err(_) => {
                skipped += 1;
                continue;
            }
        };
        scanned += 1;
        if matches!(ext, "storyboard" | "xib") {
            for cap in interface.captures_iter(&raw) {
                items.push(json!({"file":path,"text":&cap[1]}))
            }
            continue;
        }
        let is_code = matches!(ext, "dart" | "swift" | "kt");
        for cap in (if is_code { &literal } else { &markup }).captures_iter(&raw) {
            if !is_code && !cap[1].eq_ignore_ascii_case(&cap[3]) {
                continue;
            }
            let text = cap[if is_code { 1 } else { 2 }].trim();
            if !text.is_empty() {
                items.push(json!({"file":path,"text":text}))
            }
        }
    }
    drop(input);
    if !batch.wait()?.success() {
        return Err("git batch failed".into());
    }
    let (name, body) = render(target, &items)?;
    fs::create_dir(dest)?;
    fs::write(
        dest.join("report.json"),
        serde_json::to_vec_pretty(
            &json!({"source":source,"commit":sha.trim(),"target":target,"scope":"static text candidates only","scanned":scanned,"skippedCandidates":skipped,"items":items}),
        )?,
    )?;
    println!(
        "{} files / ファイル, {} labels / 固定文言, {} skipped / 除外",
        scanned,
        items.len(),
        skipped
    );
    if items.is_empty() {
        return Err("No static text / 対応する文言なし".into());
    }
    fs::write(dest.join(name), body)?;
    Ok(())
}
fn save(root: &Path, table: &str, key: &str, value: &Value) -> Result<()> {
    let db = aruaru_core::PersistentStore::open(root.join(".pl2pl-db"))?;
    db.save_schema(
        table,
        &[
            ("key".into(), aruaru_core::ColumnType::Text),
            ("data".into(), aruaru_core::ColumnType::Text),
        ],
    )?;
    db.save_row(table, key.as_bytes(), &[key.to_owned(), value.to_string()])?;
    db.persist()?;
    Ok(())
}
fn inventory(root: &Path) -> Result<()> {
    let mut list = vec![];
    for entry in fs::read_dir(root)? {
        let dir = entry?.path();
        let repo = dir.join("source");
        if !repo.join(".git").is_dir() {
            continue;
        }
        let sha = output(
            Command::new("git")
                .arg("-C")
                .arg(&repo)
                .args(["rev-parse", "HEAD"]),
        )?;
        list.push(
            json!({"directory":dir.file_name().unwrap().to_string_lossy(),"commit":sha.trim()}),
        );
    }
    list.sort_by(|a, b| a["directory"].as_str().cmp(&b["directory"].as_str()));
    save(root, "downloads", "local", &json!(list))?;
    println!("DL済み / Downloaded");
    for item in list {
        println!(
            "{}  {}",
            item["directory"].as_str().unwrap(),
            item["commit"]
        )
    }
    Ok(())
}
fn again(report: &Path, target: &str, dest: &Path) -> Result<()> {
    let v: Value = serde_json::from_slice(&fs::read(report)?)?;
    let items = v["items"].as_array().ok_or("missing items")?;
    if items.is_empty() || items.iter().any(|i| !i["text"].is_string()) {
        return Err("no valid text".into());
    }
    let (file, body) = render(target, items)?;
    fs::create_dir(dest)?;
    fs::write(dest.join(file), body)?;
    Ok(())
}

include!("github_matrix.rs");
include!("github_regression.rs");
include!("github_folders.rs");
pub fn run(args: &[String]) -> Result<()> {
    match args{
 [cmd,path] if cmd=="guide"=>existing_guide(path),
 [cmd,name,parent] if cmd=="download"=>download(name,parent,""),
 [cmd,name,parent,project] if cmd=="download"=>download(name,parent,project),
 [cmd,parent] if cmd=="folders"=>folders(parent),
 [cmd,path] if cmd=="guard-checks"=>record_guard_checks(path),
 [cmd] if cmd=="regress"=>regress(),
 [cmd] if cmd=="results"=>matrix_report(),
 [cmd,path] if cmd=="matrix"=>matrix(path,false),
 [cmd,path] if cmd=="import-checked"=>matrix(path,true),
 [cmd,root] if cmd=="list"=>inventory(Path::new(root)),
 [cmd,file,target,dest] if cmd=="again"=>again(Path::new(file),target,Path::new(dest)),
 [cmd,cat,file,rest @ ..] if cmd=="search" => search(cat,&rest.join(" "),Path::new(file)),
 [cmd,file,rank,root,target] if cmd=="get"=>{
 render(target,&[])?;
 let catalog:Value=serde_json::from_slice(&fs::read(file)?)?;
 let index=rank.parse::<usize>()?.checked_sub(1).ok_or("rank starts at 1")?;
 let row=&catalog["items"][index];
 let name=row["nameWithOwner"].as_str().ok_or("invalid rank")?;
 if !Regex::new(r"^[A-Za-z0-9][A-Za-z0-9-]*/[A-Za-z0-9_.-]+$")?.is_match(name)||name.ends_with("/.")||name.ends_with("/.."){return Err("invalid repository".into())}
 let dir=Path::new(root).join(name.replace('/',"__"));
 fs::create_dir_all(root)?;
 fs::create_dir(&dir)?;
 let repo=dir.join("source");
 output(Command::new("git").args(["-c","core.hooksPath=disabled-hooks","clone","--depth=1","--no-checkout",&format!("https://github.com/{name}.git")]).arg(&repo))?;
 inventory(Path::new(root))?;
 convert(&repo,target,&dir.join(target),row.clone())
 }
 [cmd,repo,target,dest] if cmd=="convert"=>convert(Path::new(repo),target,Path::new(dest),Value::Null),
 _=>Err("github download OWNER/REPO PARENT [PROJECT] | github folders PARENT | github search web|mobile|android|ios FILE [keywords] | github get FILE RANK ROOT react|vue|flutter | github convert REPO TARGET DEST | github list ROOT | github again REPORT TARGET DEST".into())
 }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn escape_literals() {
        let items = [json!({"text":"日本語 </script> \" $foo"})];
        for target in ["react", "vue", "flutter"] {
            let (_, body) = render(target, &items).unwrap();
            assert!(body.contains("日本語 \\u003c/script>"));
            assert_eq!(body.contains("\\$foo"), target == "flutter");
        }
        assert!(render("../escape", &items).is_err());
    }
    #[test]
    fn reject_unknown_category() {
        assert!(search("unknown", "", Path::new("unused")).is_err());
    }
}
