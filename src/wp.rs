//! ワープロ文書(専用機・ソフト)の変換の第一歩: バックアップ(`pl2pl wp-backup`)。
//!
//! 方針: 元のデータには一切書き込まない。全ファイル(フロッピーのイメージ
//! .img/.d88/.hdm などもそのまま)をバイト単位で複製し、SHA-256 と推定した形式を
//! `WP-MANIFEST.tsv` に記録して、複製後に読み直して一致を検査する。
//! 既にある出力ファイルは上書きしない。形式の推定は先頭バイトと拡張子による目安で、
//! 専用機(書院・OASYS・Rupo・文豪 など)の内部形式の解析はまだ行わない。
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Read;
use std::path::Path;

fn sha256(p: &Path) -> std::io::Result<String> {
    let mut f = fs::File::open(p)?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 { break; }
        h.update(&buf[..n]);
    }
    Ok(h.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// 先頭バイトと拡張子・大きさから形式を推定する(目安)。
pub fn detect(name: &str, head: &[u8], size: u64) -> &'static str {
    let ext = name.rsplit('.').next().unwrap_or("").to_ascii_lowercase();
    if head.starts_with(&[0xD0, 0xCF, 0x11, 0xE0]) {
        return if ext == "jtd" || ext == "jtt" { "一太郎(OLE複合) / Ichitaro" } else { "OLE複合(Word .doc / 一太郎など) / OLE compound" };
    }
    if head.starts_with(b"PK\x03\x04") {
        return match ext.as_str() { "docx" => "Word .docx", "odt" => "OpenDocument .odt", _ => "ZIP系 / ZIP-based" };
    }
    if head.starts_with(b"{\rtf") { return "RTF"; }
    if head.starts_with(b"%PDF") { return "PDF"; }
    match ext.as_str() {
        "d88" | "d77" => return "フロッピーイメージ(D88形式) / floppy image (D88)",
        "hdm" | "xdf" => return "フロッピーイメージ(2HD ベタ) / raw 2HD image",
        "fdi" => return "フロッピーイメージ(FDI) / floppy image (FDI)",
        _ => {}
    }
    // 生のディスクイメージは大きさで推定(1.44MB/1.2MB/720KB/640KB)
    match size {
        1_474_560 => return "生イメージ 2HD 1.44MB / raw image",
        1_261_568 => return "生イメージ 2HD 1.2MB(PC-98等) / raw image",
        737_280 => return "生イメージ 2DD 720KB / raw image",
        655_360 => return "生イメージ 2DD 640KB / raw image",
        _ => {}
    }
    if !head.is_empty() && head.iter().all(|&b| b >= 0x20 || matches!(b, b'\r' | b'\n' | b'\t' | 0x1a)) {
        return "テキスト(Shift_JIS などの可能性) / text";
    }
    "不明(専用機の独自形式の可能性) / unknown"
}

/// src(ファイルかフォルダー)を out へ複製し、マニフェストと検査結果を返す。
pub fn backup(src: &Path, out: &Path) -> Result<(usize, usize, Vec<String>), String> {
    let mut list: Vec<(std::path::PathBuf, std::path::PathBuf)> = vec![];
    if src.is_file() {
        list.push((src.to_path_buf(), src.file_name().unwrap().into()));
    } else {
        for e in walkdir::WalkDir::new(src).into_iter().filter_map(|e| e.ok()).filter(|e| e.file_type().is_file()) {
            let rel = e.path().strip_prefix(src).unwrap().to_path_buf();
            list.push((e.path().to_path_buf(), rel));
        }
    }
    let mut man = String::from("path\tbytes\tsha256\tformat\tverified\n");
    let (mut ok, mut skipped) = (0, 0);
    let mut notes = vec![];
    for (p, rel) in list {
        let dst = out.join(&rel);
        if dst.exists() {
            skipped += 1;
            notes.push(format!("既にあるので上書きしない / exists, not overwritten: {}", rel.display()));
            continue;
        }
        if let Some(d) = dst.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
        fs::copy(&p, &dst).map_err(|e| format!("{}: {e}", p.display()))?;
        let (a, b) = (sha256(&p).map_err(|e| e.to_string())?, sha256(&dst).map_err(|e| e.to_string())?);
        let size = fs::metadata(&p).map(|m| m.len()).unwrap_or(0);
        let mut head = vec![0u8; 512];
        let n = fs::File::open(&p).and_then(|mut f| f.read(&mut head)).unwrap_or(0);
        head.truncate(n);
        let name = rel.to_string_lossy().replace('\\', "/");
        let fmt = detect(&name, &head, size);
        let v = if a == b { ok += 1; "ok" } else { notes.push(format!("不一致 / MISMATCH: {name}")); "MISMATCH" };
        man.push_str(&format!("{name}\t{size}\t{a}\t{fmt}\t{v}\n"));
    }
    let mp = out.join("WP-MANIFEST.tsv");
    let mp = if mp.exists() { out.join(format!("WP-MANIFEST-{}.tsv", std::process::id())) } else { mp };
    fs::create_dir_all(out).map_err(|e| e.to_string())?;
    fs::write(&mp, man).map_err(|e| e.to_string())?;
    Ok((ok, skipped, notes))
}
