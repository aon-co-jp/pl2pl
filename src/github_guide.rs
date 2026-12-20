// Sidecars stay outside the checkout. Never read file contents, Git credentials
// or local untracked files while preparing a portable list of entry points.
fn guide_files(
    dir: &Path,
    name: &str,
    commit: &str,
) -> Result<(std::path::PathBuf, std::path::PathBuf)> {
    use std::io::Write;
    let tree = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["ls-tree", "-r", "-z", "--name-only", commit])
        .output()?;
    if !tree.status.success() {
        return Err("Cannot list Git tree".into());
    }
    let mut files = vec![];
    let mut entries = vec![];
    let mut roots = std::collections::BTreeSet::new();
    for bytes in tree.stdout.split(|b| *b == 0).filter(|p| !p.is_empty()) {
        let path = String::from_utf8_lossy(bytes).into_owned();
        if let Some((folder, _)) = path.split_once('/') {
            roots.insert(folder.to_owned());
        }
        let base = path.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
        if path.matches('/').count() <= 2
            && (base.starts_with("readme")
                || base.starts_with("license")
                || matches!(
                    base.as_str(),
                    "copying"
                        | "agents.md"
                        | "claude.md"
                        | "cargo.toml"
                        | "package.json"
                        | "requirements.txt"
                        | "pyproject.toml"
                        | "composer.json"
                        | "pom.xml"
                        | "build.gradle"
                        | "build.gradle.kts"
                        | "makefile"
                        | "cmakelists.txt"
                        | "go.mod"
                        | "pubspec.yaml"
                        | "index.html"
                        | "index.php"
                        | "main.rs"
                        | "main.py"
                        | "main.dart"
                        | "app.tsx"
                        | "app.jsx"
                        | "dockerfile"
                        | "gemfile"
                        | "fpm.toml"
                        | "global.json"
                )
                || base.ends_with(".sln")
                || base.ends_with(".csproj"))
        {
            entries.push(path.clone());
        }
        files.push(path);
    }
    entries.sort_by_key(|p| {
        (
            p.matches('/').count(),
            !p.to_ascii_lowercase().starts_with("readme"),
        )
    });
    let folder = dir.file_name().ok_or("missing folder")?.to_string_lossy();
    let parent = dir.parent().ok_or("no parent")?;
    let url = if name.is_empty() {
        String::new()
    } else {
        format!("https://github.com/{name}")
    };
    let mut md=format!("# {folder} · pl2pl\n\n## Claude / Codex\n\n対象フォルダ / Open this folder\n\n    {}\n\n取得元 / Source — {url}\n\nGit commit — {commit}\n\n追跡ファイル / Tracked paths — {}\n\n## 最初に確認するファイル / Entry points\n\n",dir.display(),files.len());
    for item in entries.iter().take(50) {
        md.push_str(&format!("    {}\n", item.escape_debug()));
    }
    md.push_str("\n## 主なフォルダ / Top-level directories\n\n");
    for folder in roots.iter().take(80) {
        md.push_str(&format!("    {}\n", folder.escape_debug()));
    }
    md.push_str("\n同名の JSON に取得時点の全追跡パスを収録。元のライセンスを確認してから再利用してください。\nThe companion JSON lists all tracked paths at this revision. Review the original license before reuse.\n");
    let meta = json!({"folder":folder,"local_path":dir,"source":url,"commit":commit,"entry_points":entries,"directories":roots,"tracked_paths":files});
    for i in 0..1000 {
        let stem = if i == 0 {
            format!("{folder}.pl2pl")
        } else {
            format!("{folder}.pl2pl-{i}")
        };
        let a = parent.join(format!("{stem}.md"));
        let b = parent.join(format!("{stem}.json"));
        if a.try_exists()? || b.try_exists()? {
            continue;
        }
        let mut one = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&a)?;
        let two = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&b)?;
        one.write_all(md.as_bytes())?;
        let mut writer = std::io::BufWriter::new(two);
        serde_json::to_writer_pretty(&mut writer, &meta)?;
        writer.flush()?;
        return Ok((a, b));
    }
    Err("no free guide filename".into())
}
fn existing_guide(path: &str) -> Result<()> {
    let dir = std::path::absolute(path)?;
    if !dir.join(".git").is_dir() {
        return Err("Select a Git working tree / Git作業フォルダを指定してください".into());
    }
    let git = |args: &[&str]| output(Command::new("git").arg("-C").arg(&dir).args(args));
    let commit = git(&["rev-parse", "HEAD"])?;
    let origin = git(&["remote", "get-url", "origin"]).unwrap_or_default();
    let name = origin
        .trim()
        .strip_prefix("https://github.com/")
        .or_else(|| origin.trim().strip_prefix("git@github.com:"))
        .unwrap_or("");
    let name = name.strip_suffix(".git").unwrap_or(name);
    let name = if Regex::new(r"^[a-zA-Z0-9-]+/[a-zA-Z0-9_.-]+$")?.is_match(name) {
        name
    } else {
        ""
    };
    let (md, json) = guide_files(&dir, name, commit.trim())?;
    println!("{}\n{}", md.display(), json.display());
    Ok(())
}
