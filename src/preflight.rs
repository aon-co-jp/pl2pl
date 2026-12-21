//! Planning estimate, not a measured peak or a reservation.
const MIB: u64 = 1 << 20;

pub fn estimate(total: u64, largest: u64, count: u64, lines: u64, browser: bool) -> u64 {
    // Runtime, retained source/output, parser workspace, line bookkeeping, file metadata.
    let base = if browser { 96 } else { 48 };
    let bytes = (base * MIB)
        .saturating_add(total.saturating_mul(if browser { 16 } else { 4 }))
        .saturating_add(largest.saturating_mul(24))
        .saturating_add(lines.saturating_mul(96))
        .saturating_add(count.saturating_mul(4096));
    bytes.div_ceil(MIB)
}

#[cfg(not(target_arch = "wasm32"))]
pub fn check(path: &std::path::Path, command: &str) {
    use std::io::Read;
    let mut total = 0u64;
    let mut largest = 0;
    let mut count = 0;
    let mut lines = 0u64;
    let mut chunk = [0u8; 65536];
    let mut partial = false;
    let exts: &[&str] = match command {
        "c2rust" => &["c", "cpp", "cc", "cxx"],
        "c2cpp" | "cport" => &["c", "h"],
        "c2f" | "c2go" | "c2py" => &["c"],
        "rust2c" | "rust2go" | "rust2py" | "rust2mojo" | "rust2f" => &["rs"],
        "cpp2c" | "vcpp2rust" => &["cpp", "cc", "cxx"],
        "f2rust" | "f2c" => &["f90", "f95", "f03", "f08", "f", "for"],
        "vba2py" => &["bas", "cls", "vba"],
        "py2rust" => &["py"],
        "go2rust" => &["go"],
        "js2rust" => &["js"],
        "cs2rust" => &["cs"],
        "fs2rust" => &["fs", "fsx"],
        "basic2rust" => &["bas", "n88"],
        _ => &[],
    };
    let single = path.is_file();
    let mut stack = vec![path.to_owned()];
    while let Some(p) = stack.pop() {
        let Ok(meta) = std::fs::symlink_metadata(&p) else {
            partial = true;
            continue;
        };
        if meta.is_dir() {
            if p != path
                && matches!(
                    p.file_name().and_then(|v| v.to_str()),
                    Some(
                        ".git"
                            | "target"
                            | "node_modules"
                            | "build"
                            | "venv"
                            | ".venv"
                            | "site-packages"
                            | "__pycache__"
                    )
                )
            {
                continue;
            }
            if let Ok(dir) = std::fs::read_dir(&p) {
                for e in dir {
                    if let Ok(e) = e {
                        stack.push(e.path())
                    } else {
                        partial = true
                    }
                }
            } else {
                partial = true
            }
        } else if meta.is_file() {
            if !single
                && !exts.is_empty()
                && !exts
                    .iter()
                    .any(|e| p.extension().is_some_and(|x| x.eq_ignore_ascii_case(e)))
            {
                continue;
            }
            total = total.saturating_add(meta.len());
            count += 1;
            largest = largest.max(meta.len());
            let mut file_lines = 0u64;
            let scan = std::fs::File::open(&p).and_then(|mut file| loop {
                let n = file.read(&mut chunk)?;
                if n == 0 {
                    return Ok(());
                }
                file_lines += open_cpu::count_byte(&chunk[..n], b'\n') as u64;
            });
            if scan.is_err() {
                partial = true;
                file_lines = file_lines.max(meta.len() / 40)
            }
            lines = lines.saturating_add(file_lines + 1);
        } else if meta.is_symlink() {
            partial = true
        }
    }
    if partial {
        eprintln!("一部の項目を除外した概算です / Partial estimate: some entries were skipped.");
    }
    if count == 0 {
        return;
    }
    let need = estimate(total, largest, count, lines, false);
    let Ok(mut sys) = sysinfo::System::new() else {
        eprintln!("{}", message(need, None));
        return;
    };
    let _ = sys.refresh_memory();
    let free = if sys.total_memory() > 0 {
        Some(sys.available_memory() / MIB)
    } else {
        None
    };
    eprintln!("{}", message(need, free));
}

#[cfg(not(target_arch = "wasm32"))]
fn message(need: u64, free: Option<u64>) -> String {
    let mut msg = format!("open-cpu | 推定必要メモリ / Estimated RAM: {need} MiB");
    if let Some(free) = free {
        msg += &format!(" | 利用可能 / Available: {free} MiB");
        if need.saturating_mul(5) >= free.saturating_mul(4) {
            let extra = need.saturating_sub(free);
            msg+=&format!("\n警告: メモリ不足のおそれがあります。推定不足分 {extra} MiB。入力を分割するか空きメモリを増やしてください。\nWARNING: Low memory risk. Estimated shortfall: {extra} MiB. Split the input or free more RAM.");
        }
    } else {
        msg += " | 空き容量不明 / Available RAM unknown"
    }
    msg
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn warning() {
        assert!(message(120, Some(100)).contains("20 MiB."));
        assert!(message(80, Some(100)).contains("WARNING"));
        assert!(!message(79, Some(100)).contains("WARNING"));
        assert!(message(100, None).contains("unknown"));
    }
    #[test]
    fn density() {
        assert!(estimate(MIB, MIB, 1, 100000, false) > estimate(MIB, MIB, 1, 1000, false));
    }
}
