// Interactive downloads use a normal working tree. The old get command remains
// a separate no-checkout path for unattended sampling.
fn valid_component(s: &str) -> bool {
    let base = s
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    !s.is_empty()
        && s.trim() == s
        && !s.ends_with('.')
        && !s
            .chars()
            .any(|c| c.is_control() || r#"<>:"/\|?*"#.contains(c))
        && !matches!(
            base.as_str(),
            "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
        )
        && !["COM", "LPT"].iter().any(|p| {
            base.strip_prefix(p)
                .is_some_and(|v| v.chars().count() == 1 && "0123456789¹²³".contains(v))
        })
        && !matches!(s.to_ascii_lowercase().as_str(), ".git" | ".pl2pl-db")
}
fn layout(
    parent: &Path,
    project: &str,
    repo: &str,
) -> Result<(std::path::PathBuf, std::path::PathBuf)> {
    if !valid_component(repo) || (!project.is_empty() && !valid_component(project)) {
        return Err("Invalid folder name / フォルダ名に使用できない文字または予約名です".into());
    }
    if !parent.is_absolute() {
        return Err("Select an absolute path / 絶対パスを指定してください".into());
    }
    let root = if parent
        .file_name()
        .is_some_and(|n| n.eq_ignore_ascii_case("pl2pl"))
    {
        parent.to_path_buf()
    } else {
        parent.join("pl2pl")
    };
    let dest = root.join(project).join(repo);
    Ok((root, dest))
}
fn safe_dir(p: &Path) -> Result<()> {
    match fs::create_dir(p) {
        Ok(()) => (),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => (),
        Err(e) => return Err(e.into()),
    }
    let m = fs::symlink_metadata(p)?;
    if !m.is_dir() || m.is_symlink() {
        return Err("Folder is a link or file / リンクまたはファイルです".into());
    }
    #[cfg(windows)]
    {
        use std::os::windows::fs::MetadataExt;
        if m.file_attributes() & 0x400 != 0 {
            return Err("Reparse point / 別の場所へのリンクです".into());
        }
    }
    Ok(())
}
fn download(input: &str, parent: &str, project: &str) -> Result<()> {
    let raw = input.trim().trim_end_matches('/');
    let name = raw.strip_prefix("https://github.com/").unwrap_or(raw);
    let name = name.strip_suffix(".git").unwrap_or(name);
    if !Regex::new(r"^[a-zA-Z0-9][a-zA-Z0-9-]*/[a-zA-Z0-9_.-]+$")?.is_match(name) {
        return Err("Use OWNER/REPOSITORY or https://github.com/OWNER/REPOSITORY".into());
    }
    let repo = name.split_once('/').unwrap().1;
    let parent = Path::new(parent);
    let project = project.trim();
    let (root, dest) = layout(parent, project, repo)?;
    if !parent.is_dir() {
        return Err("Choose an existing parent folder / 既存の親フォルダを選択してください".into());
    }
    safe_dir(&root)?;
    if !project.is_empty() {
        let folder = root.join(project);
        safe_dir(&folder)?;
        if folder.join(".git").try_exists()? {
            return Err(
                "Project is already a repository / 既存リポジトリの中には作成できません".into(),
            );
        }
    }
    if dest.try_exists()? {
        return Err(format!("Already exists / 上書きしません: {}", dest.display()).into());
    }
    safe_dir(&root.join(".pl2pl-db"))?;
    output(Command::new("git").arg("--version"))?;
    fs::create_dir(&dest)?;
    let url = format!("https://github.com/{name}.git");
    let result = output(
        Command::new("git")
            .env("GIT_TERMINAL_PROMPT", "0")
            .args([
                "-c",
                &format!(
                    "core.hooksPath={}",
                    root.join(".pl2pl-db").join("disabled-hooks").display()
                ),
                "-c",
                "core.symlinks=false",
                "clone",
                "--depth=1",
                "--no-recurse-submodules",
                "--",
                &url,
            ])
            .arg(&dest),
    );
    if let Err(e) = result {
        // Only the empty directory created above may be removed.
        let _ = fs::remove_dir(&dest);
        return Err(e);
    }
    let revision = output(
        Command::new("git")
            .arg("-C")
            .arg(&dest)
            .args(["rev-parse", "HEAD"]),
    )?;
    let (md, manifest) = guide_files(&dest, name, revision.trim())?;
    let relative = dest
        .strip_prefix(&root)?
        .to_string_lossy()
        .replace('\\', "/");
    save(
        &root,
        "github_folders",
        &relative,
        &json!({"repository":name,"project":project,"guide":md.strip_prefix(&root)?,"manifest":manifest.strip_prefix(&root)?,"directory":relative,"commit":revision.trim()}),
    )?;
    println!("{}", dest.display());
    Ok(())
}
fn folders(parent: &str) -> Result<()> {
    let (root, _) = layout(Path::new(parent), "", "example")?;
    if !root.join(".pl2pl-db").is_dir() {
        println!("[]");
        return Ok(());
    }
    let db = aruaru_core::PersistentStore::open(root.join(".pl2pl-db"))?;
    let mut rows = vec![];
    for (_, fields) in db.scan_table("github_folders")? {
        let mut r: Value = serde_json::from_str(fields.get(1).ok_or("invalid folder record")?)?;
        let dest = root.join(r["directory"].as_str().ok_or("invalid path")?);
        r["local_path"] = json!(dest);
        if let Some(file) = r["guide"].as_str() {
            r["guide_path"] = json!(root.join(file));
        }
        r["present"] = json!(dest.join(".git").is_dir());
        rows.push(r)
    }
    println!("{}", serde_json::to_string_pretty(&rows)?);
    Ok(())
}
#[cfg(test)]
mod layout_tests {
    use super::*;
    #[test]
    fn optional_group() {
        let base = std::env::temp_dir();
        let (root, dest) = layout(&base, "", "OpenCalc").unwrap();
        assert_eq!(dest, base.join("pl2pl/OpenCalc"));
        assert_eq!(
            layout(&root, "通販 サイト", "OpenCalc").unwrap().1,
            root.join("通販 サイト/OpenCalc")
        );
    }
    #[test]
    fn invalid_names() {
        for name in [
            "..",
            ".",
            "a/b",
            r"a\b",
            "C:",
            "con.txt",
            "LPT1",
            "test.",
            ".git",
            ".pl2pl-db",
            "A*",
        ] {
            assert!(!valid_component(name), "{name}");
        }
    }
}

include!("github_guide.rs");
