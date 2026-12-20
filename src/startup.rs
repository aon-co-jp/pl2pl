//! Stable release builds only. Trust the official repository over HTTPS.
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{Read, Write},
    path::Path,
    time::Duration,
};

const BASE: &str = "https://github.com/aon-co-jp/pl2pl/releases";
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn version(tag: &str) -> Option<[u32; 3]> {
    let mut parts = tag.strip_prefix('v')?.split('.');
    let mut values = [0; 3];
    for v in &mut values {
        let s = parts.next()?;
        *v = s.parse().ok()?;
        if s != v.to_string() {
            return None;
        }
    }
    parts.next().is_none().then_some(values)
}

fn fetch(url: &str, limit: u64, seconds: u64) -> Result<Vec<u8>> {
    let mut response = ureq::get(url)
        .config()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(seconds)))
        .build()
        .call()?;
    let mut data = Vec::new();
    response
        .body_mut()
        .as_reader()
        .take(limit + 1)
        .read_to_end(&mut data)?;
    if data.is_empty() || data.len() as u64 > limit {
        return Err("invalid download size".into());
    }
    Ok(data)
}
fn install(exe: &Path, bytes: &[u8], digest: &str) -> Result<()> {
    let actual = Sha256::digest(bytes)
        .iter()
        .map(|x| format!("{x:02x}"))
        .collect::<String>();
    if actual != digest || bytes.is_empty() {
        return Err("SHA-256 mismatch".into());
    }
    let stage = exe.with_extension(format!("new-{}", std::process::id()));
    let mut file = fs::File::create_new(&stage)?;
    let result = (|| -> Result<()> {
        file.write_all(bytes)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(fs::Permissions::from_mode(0o755))?;
        }
        file.sync_all()?;
        drop(file);
        let backup = exe.with_extension("previous");
        if backup.exists() {
            fs::remove_file(&backup)?
        }
        #[cfg(not(windows))]
        fs::hard_link(exe, &backup)?;
        #[cfg(windows)]
        fs::rename(exe, &backup)?;
        if let Err(e) = fs::rename(&stage, exe) {
            #[cfg(windows)]
            fs::rename(&backup, exe)?;
            return Err(e.into());
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(&stage);
    }
    result
}
fn check(exe: &Path, current: &str, asset: &str, force: bool) -> Result<()> {
    let current_version = version(current).ok_or("not a stable release")?;
    let marker = exe.with_extension("update-check");
    if !force
        && fs::metadata(&marker)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age < Duration::from_secs(86400))
    {
        return Ok(());
    }
    // Exclude concurrent updaters. Never follow a pre-existing marker when writing.
    let binary = fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(false)
        .open(exe.with_extension("update-lock"))?;
    binary.try_lock()?;
    if !force {
        if marker.exists() {
            fs::remove_file(&marker)?;
        }
        fs::File::create_new(&marker)?;
    }
    let raw = fetch(
        &format!("{BASE}/latest/download/pl2pl-update.txt"),
        16384,
        4,
    )?;
    let mut lines = std::str::from_utf8(&raw)?.lines();
    let tag = lines.next().ok_or("missing version")?;
    let newer = version(tag).ok_or("invalid release")? > current_version;
    if newer {
        let hash = lines
            .find_map(|line| {
                let (sha, name) = line.split_once("  ")?;
                (name == asset && sha.len() == 64).then_some(sha)
            })
            .ok_or("no matching platform")?;
        let data = fetch(
            &format!("{BASE}/download/{tag}/{asset}"),
            128 * 1024 * 1024,
            60,
        )?;
        install(exe, &data, hash)?;
        eprintln!("Updated / 更新完了 {current} → {tag} (next launch / 次回起動から)");
    } else if force {
        eprintln!("Up to date / 最新版 {current}")
    }
    if marker.exists() {
        fs::remove_file(&marker)?;
    }
    fs::File::create_new(marker)?;
    Ok(())
}

pub fn startup(force: bool) -> Result<()> {
    let (Some(tag), Some(asset)) = (
        option_env!("PL2PL_RELEASE_TAG"),
        option_env!("PL2PL_RELEASE_ASSET"),
    ) else {
        if force {
            return Err("Official releases only / 公式配布版のみ".into());
        }
        return Ok(());
    };
    if version(tag).is_none() {
        return Ok(());
    }
    if !force
        && (std::env::var_os("CI").is_some()
            || std::env::var("PL2PL_AUTO_UPDATE").as_deref() == Ok("0"))
    {
        return Ok(());
    }
    let exe = std::env::current_exe()?;
    if exe.file_stem().and_then(|n| n.to_str()) != Some("pl2pl")
        || exe.starts_with("/usr")
        || exe.starts_with("/opt")
    {
        if force {
            return Err("Use your package manager / パッケージ管理で更新してください".into());
        }
        return Ok(());
    }
    check(&exe, tag, asset, force)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_versions() {
        assert!(version("v1.10.0") > version("v1.9.99"));
        for s in ["v1.0", "v0.2.3-rc", "v1.2.3/other", "v01.2.3", "v1.2.3.4"] {
            assert!(version(s).is_none())
        }
    }
    #[test]
    fn verified_swap() {
        let dir = std::env::temp_dir().join(format!("pl2pl-update-test-{}", std::process::id()));
        fs::create_dir(&dir).unwrap();
        let exe = dir.join("pl2pl.exe");
        fs::write(&exe, b"old").unwrap();
        assert!(install(&exe, b"abc", "wrong").is_err());
        assert_eq!(fs::read(&exe).unwrap(), b"old");
        install(
            &exe,
            b"abc",
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
        )
        .unwrap();
        assert_eq!(fs::read(&exe).unwrap(), b"abc");
        assert_eq!(fs::read(exe.with_extension("previous")).unwrap(), b"old");
        fs::remove_file(exe.with_extension("previous")).unwrap();
        fs::remove_file(exe).unwrap();
        fs::remove_dir(dir).unwrap();
    }
}
