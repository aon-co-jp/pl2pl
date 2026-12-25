// Resolve only a sibling binary. Never search the input directory or PATH.
pub fn run(from: &str, to: &str, path: &str) -> Result<(), String> {
    use std::io::{Read, Write};
    use std::process::{Command, Stdio};
    if !matches!(
        from,
        "page-html" | "page-vue" | "page-svelte" | "page-react"
    ) {
        return Err("--rmojo requires page-html, page-vue, page-svelte or page-react input".into());
    }
    let target = to.strip_prefix("page-").ok_or("expected page- target")?;
    let mut source = String::new();
    std::fs::File::open(path)
        .and_then(|file| file.take(16385).read_to_string(&mut source))
        .map_err(|e| e.to_string())?;
    if source.len() > 16384 {
        return Err("single element too large".into());
    }
    let request =
        serde_json::json!({"from":&from[5..],"source":source, "target":target}).to_string();
    let exe = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name(format!("pl2pl-port{}", std::env::consts::EXE_SUFFIX));
    let mut child = Command::new(exe)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .map_err(|e| format!("Install pl2pl-port beside pl2pl: {e}"))?;
    let sent = child
        .stdin
        .take()
        .ok_or("missing child stdin")?
        .write_all(request.as_bytes());
    let output = child.wait_with_output().map_err(|e| e.to_string())?;
    sent.map_err(|e| e.to_string())?;
    if !output.status.success() || output.stdout.is_empty() {
        return Err("RMojo page conversion failed".into());
    }
    std::io::stdout()
        .write_all(&output.stdout)
        .map_err(|e| e.to_string())
}
