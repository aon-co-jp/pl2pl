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

/// FAT12 のフロッピーイメージ(MS-DOS 形式。NEC 文豪・PC-98 と共通の形式を含む)から
/// 全ファイルを取り出す。イメージには書き込まない。ブートセクターの BPB を読み、
/// 無いときは大きさから 1.2MB(1024 バイト/セクター、PC-98)を仮定する。
pub fn extract_fat12(img: &[u8], out: &Path) -> Result<Vec<String>, String> {
    let u16le = |o: usize| u16::from_le_bytes([img[o], img[o + 1]]) as usize;
    if img.len() < 512 { return Err("小さすぎる / too small".into()); }
    let (bps, spc, rsv, nfat, nroot, spf) = {
        let b = u16le(11);
        if [512, 1024, 2048].contains(&b) && img[13] != 0 && img[16] != 0 {
            (b, img[13] as usize, u16le(14), img[16] as usize, u16le(17), u16le(22))
        } else if img.len() == 1_261_568 {
            (1024, 1, 1, 2, 192, 2) // PC-98 2HD の標準値(目安)
        } else {
            return Err("BPB が無く形式を判定できない / no BPB".into());
        }
    };
    let fat = rsv * bps;
    let root = fat + nfat * spf * bps;
    let data = root + nroot * 32;
    let cl = spc * bps;
    if data > img.len() { return Err("BPB が大きさと合わない / BPB inconsistent".into()); }
    let next = |c: usize| -> usize {
        let o = fat + c * 3 / 2;
        let v = u16le(o);
        if c & 1 == 1 { v >> 4 } else { v & 0xFFF }
    };
    let mut got = vec![];
    // (ディレクトリの開始位置, 項目数か 0=クラスター連鎖, 相対パス)
    let mut stack: Vec<(Option<usize>, String)> = vec![(None, String::new())];
    while let Some((start, prefix)) = stack.pop() {
        let entries: Vec<u8> = match start {
            None => img[root..data].to_vec(),
            Some(c0) => {
                let mut v = vec![]; let mut c = c0; let mut guard = 0;
                while (2..0xFF0).contains(&c) && guard < 4096 {
                    let o = data + (c - 2) * cl;
                    if o + cl > img.len() { break; }
                    v.extend_from_slice(&img[o..o + cl]); c = next(c); guard += 1;
                }
                v
            }
        };
        for e in entries.chunks(32) {
            if e.len() < 32 || e[0] == 0 { break; }
            if e[0] == 0xE5 || e[0] == b'.' || e[11] == 0x0F || e[11] & 0x08 != 0 { continue; }
            // 名前は Shift_JIS として読めれば日本語に戻し、読めないときだけ %XX で残す
            let part = |b: &[u8]| -> String { let n = b.iter().rposition(|&x| x != b' ').map_or(0, |i| i + 1);
                // Shift_JIS として正しく読めて、ファイル名に使えない文字が無ければ日本語の名前に戻す
                let (txt, _, bad) = encoding_rs::SHIFT_JIS.decode(&b[..n]);
                if !bad && !txt.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c)) { return txt.into_owned(); }
                b[..n].iter().map(|&x| if x.is_ascii_graphic() { (x as char).to_string() } else { format!("%{x:02X}") }).collect::<String>().trim_end().to_string() };
            // MS-DOS は先頭バイトが 0xE5 の名前(Shift_JIS の一部の漢字)を 0x05 で記録する
            let mut nm = e[0..8].to_vec();
            if nm[0] == 0x05 { nm[0] = 0xE5; }
            let base = part(&nm).trim_end_matches(' ').to_string();
            let ext = part(&e[8..11]).trim_end_matches(' ').to_string();
            let name = if ext.is_empty() { base } else { format!("{base}.{ext}") };
            let rel = if prefix.is_empty() { name } else { format!("{prefix}/{name}") };
            let c0 = u16::from_le_bytes([e[26], e[27]]) as usize;
            if e[11] & 0x10 != 0 { stack.push((Some(c0), rel)); continue; }
            let size = u32::from_le_bytes([e[28], e[29], e[30], e[31]]) as usize;
            let mut buf = Vec::with_capacity(size); let mut c = c0; let mut guard = 0;
            while buf.len() < size && (2..0xFF0).contains(&c) && guard < 8192 {
                let o = data + (c - 2) * cl;
                if o + cl > img.len() { break; }
                buf.extend_from_slice(&img[o..o + cl]); c = next(c); guard += 1;
            }
            buf.truncate(size);
            let dst = out.join(&rel);
            if dst.exists() { got.push(format!("{rel}\t既にあるので上書きせず / exists")); continue; }
            if let Some(d) = dst.parent() { fs::create_dir_all(d).map_err(|e| e.to_string())?; }
            fs::write(&dst, &buf).map_err(|e| e.to_string())?;
            got.push(format!("{rel}\t{}{}", buf.len(), if buf.len() < size { "\t途中で切れている / truncated" } else { "" }));
        }
    }
    Ok(got)
}

/// D88 形式(日本のエミュレーターで広く使われるフロッピーイメージ)を、
/// セクターを番号順に並べた「ベタ」イメージへ直す。ヘッダー 0x2B0 バイト
/// (名前17・予備9・書き込み禁止1・媒体1・全体の大きさ4・トラック位置4×164)、
/// 各セクターは 16 バイトの見出し(C,H,R,N・セクター数・密度・削除・状態・予備5・データ長)+データ。
pub fn d88_to_raw(d: &[u8]) -> Result<Vec<u8>, String> {
    if d.len() < 0x2B0 { return Err("D88 として小さすぎる / too small for D88".into()); }
    let u32le = |o: usize| u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]) as usize;
    let total = u32le(0x1C);
    if total != d.len() { return Err(format!("D88 の大きさ欄 {total} が実際 {} と合わない / size mismatch", d.len())); }
    let mut raw = vec![];
    for t in 0..164 {
        let mut o = u32le(0x20 + t * 4);
        if o == 0 { continue; }
        if o >= d.len() { return Err(format!("トラック {t} の位置が範囲外 / track offset out of range")); }
        let n = u16::from_le_bytes([d[o + 4], d[o + 5]]) as usize;
        let mut secs: Vec<(u8, Vec<u8>)> = vec![];
        for _ in 0..n {
            if o + 16 > d.len() { return Err("セクター見出しが切れている / truncated".into()); }
            let r = d[o + 2];
            let len = u16::from_le_bytes([d[o + 14], d[o + 15]]) as usize;
            if o + 16 + len > d.len() { return Err("セクターデータが切れている / truncated".into()); }
            secs.push((r, d[o + 16..o + 16 + len].to_vec()));
            o += 16 + len;
        }
        secs.sort_by_key(|s| s.0);
        for (_, s) in secs { raw.extend(s); }
    }
    Ok(raw)
}

/// Shift_JIS(CR LF・末尾の 0x1A を含む)の文書を UTF-8(LF)に変換する。
/// 読めないバイトがあれば置換文字になり、その数を返す。
pub fn sjis_to_utf8(b: &[u8]) -> (String, usize) {
    let b = match b.iter().position(|&x| x == 0x1A) { Some(i) => &b[..i], None => b };
    let (t, _, _) = encoding_rs::SHIFT_JIS.decode(b);
    let bad = t.matches('\u{FFFD}').count();
    (t.replace("\r\n", "\n"), bad)
}

/// UTF-8 の文章を RTF に書き出す。ASCII 以外は \uN? (符号付き16ビット、補助面はサロゲート対)で表す。
/// 段落は改行ごとに \par。書式(罫線・ルビ・外字)はまだ扱わない。
pub fn to_rtf(text: &str) -> String {
    let mut o = String::from(r"{\rtf1\ansi\ansicpg932\deff0{\fonttbl{\f0 MS Mincho;}}\uc1");
    o.push('\n');
    for line in text.split('\n') {
        for c in line.chars() {
            match c {
                '\\' | '{' | '}' => { o.push('\\'); o.push(c); }
                '\t' => o.push_str(r"\tab "),
                c if (c as u32) < 0x80 => o.push(c),
                c => {
                    let mut b = [0u16; 2];
                    for u in c.encode_utf16(&mut b) { o.push_str(&format!(r"\u{}?", *u as i16)); }
                }
            }
        }
        o.push_str(r"\par");
        o.push('\n');
    }
    o.push('}');
    o
}

fn crc32(d: &[u8]) -> u32 {
    let mut c = 0xFFFF_FFFFu32;
    for &b in d {
        c ^= b as u32;
        for _ in 0..8 { c = if c & 1 != 0 { (c >> 1) ^ 0xEDB8_8320 } else { c >> 1 }; }
    }
    !c
}

/// 最小の docx(無圧縮 zip、段落=1行)。
pub fn to_docx(text: &str) -> Vec<u8> {
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let mut body = String::new();
    for l in text.lines() {
        body.push_str(&format!(r#"<w:p><w:r><w:t xml:space="preserve">{}</w:t></w:r></w:p>"#, esc(l)));
    }
    let files: Vec<(&str, String)> = vec![
        ("[Content_Types].xml", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#.into()),
        ("_rels/.rels", r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#.into()),
        ("word/document.xml", format!(r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>{}</w:body></w:document>"#, body)),
    ];
    let (mut out, mut cd) = (Vec::new(), Vec::new());
    for (name, data) in &files {
        let (n, d) = (name.as_bytes(), data.as_bytes());
        let (crc, off) = (crc32(d), out.len() as u32);
        let mut h = Vec::new();
        h.extend_from_slice(&[20, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        h.extend_from_slice(&crc.to_le_bytes());
        h.extend_from_slice(&(d.len() as u32).to_le_bytes());
        h.extend_from_slice(&(d.len() as u32).to_le_bytes());
        h.extend_from_slice(&(n.len() as u16).to_le_bytes());
        h.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&0x0403_4b50u32.to_le_bytes());
        out.extend_from_slice(&h); out.extend_from_slice(n); out.extend_from_slice(d);
        cd.extend_from_slice(&0x0201_4b50u32.to_le_bytes());
        cd.extend_from_slice(&[20, 0]); cd.extend_from_slice(&h);
        cd.extend_from_slice(&[0u8; 10]); cd.extend_from_slice(&off.to_le_bytes()); cd.extend_from_slice(n);
    }
    let (cdo, cdl) = (out.len() as u32, cd.len() as u32);
    out.extend_from_slice(&cd);
    out.extend_from_slice(&0x0605_4b50u32.to_le_bytes());
    out.extend_from_slice(&[0, 0, 0, 0]);
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&(files.len() as u16).to_le_bytes());
    out.extend_from_slice(&cdl.to_le_bytes()); out.extend_from_slice(&cdo.to_le_bytes());
    out.extend_from_slice(&[0, 0]);
    out
}

/// RTF から本文だけを取り出す(\uN?・\par・\tab・エスケープ・\'hh(CP932)。fonttbl 等の宛先グループは読み飛ばす)。
pub fn from_rtf(s: &str) -> String {
    let b = s.as_bytes();
    let (mut i, mut out, mut skip_depth, mut depth) = (0usize, String::new(), 0usize, 0usize);
    let mut pend: Vec<u8> = Vec::new();
    let mut hi: Option<u16> = None;
    let flush = |pend: &mut Vec<u8>, out: &mut String| {
        if !pend.is_empty() { out.push_str(&sjis_to_utf8(pend).0); pend.clear(); }
    };
    while i < b.len() {
        let c = b[i];
        match c {
            b'{' => { depth += 1; i += 1; }
            b'}' => { if skip_depth == depth { skip_depth = 0; } depth = depth.saturating_sub(1); i += 1; }
            b'\\' => {
                i += 1;
                if i >= b.len() { break; }
                let n = b[i];
                if n == b'\\' || n == b'{' || n == b'}' {
                    if skip_depth == 0 { flush(&mut pend, &mut out); out.push(n as char); }
                    i += 1; continue;
                }
                if n == b'\'' {
                    let h = u8::from_str_radix(std::str::from_utf8(&b[i + 1..(i + 3).min(b.len())]).unwrap_or("3f"), 16).unwrap_or(b'?');
                    if skip_depth == 0 { pend.push(h); }
                    i += 3; continue;
                }
                let st = i;
                while i < b.len() && b[i].is_ascii_alphabetic() { i += 1; }
                let w = std::str::from_utf8(&b[st..i]).unwrap_or("");
                let ns = i;
                if i < b.len() && (b[i] == b'-' || b[i].is_ascii_digit()) { i += 1; while i < b.len() && b[i].is_ascii_digit() { i += 1; } }
                let num: i32 = std::str::from_utf8(&b[ns..i]).unwrap_or("").parse().unwrap_or(0);
                if i < b.len() && b[i] == b' ' { i += 1; }
                if skip_depth != 0 { continue; }
                match w {
                    "fonttbl" | "colortbl" | "stylesheet" | "info" | "pict" | "*" => skip_depth = depth,
                    "par" | "line" => { flush(&mut pend, &mut out); out.push('\n'); }
                    "tab" => { flush(&mut pend, &mut out); out.push('\t'); }
                    "u" => {
                        flush(&mut pend, &mut out);
                        let u = (num as i16) as u16;
                        if (0xD800..0xDC00).contains(&u) { hi = Some(u); }
                        else if let (Some(h), true) = (hi.take(), (0xDC00..0xE000).contains(&u)) {
                            if let Some(ch) = char::from_u32(0x10000 + (((h - 0xD800) as u32) << 10) + (u - 0xDC00) as u32) { out.push(ch); }
                        } else if let Some(ch) = char::from_u32(u as u32) { out.push(ch); }
                        if i < b.len() && b[i] != b'\\' && b[i] != b'{' && b[i] != b'}' { i += 1; } // \uc1 の代替1文字
                    }
                    _ => {}
                }
                if st == ns && n == b'*' { i += 1; skip_depth = depth; }
            }
            b'\r' | b'\n' => { i += 1; }
            _ => { if skip_depth == 0 { flush(&mut pend, &mut out); out.push(c as char); } i += 1; }
        }
    }
    flush(&mut pend, &mut out);
    out
}

#[cfg(test)]
mod rtf_tests {
    #[test]
    fn rtf_roundtrip() {
        let t = "日本語 \\{a}\n①テスト😀\n";
        assert_eq!(super::from_rtf(&super::to_rtf(t)).trim_end(), t.trim_end());
        assert_eq!(super::from_rtf(r"{\rtf1{\fonttbl{\f0 X;}}\'93\'fa\par}"), "日\n");
    }
}

/// zip の中のファイルを1つ取り出す(無圧縮と deflate に対応、中央ディレクトリから探す)。
pub fn zip_entry(z: &[u8], want: &str) -> Option<Vec<u8>> {
    let rd16 = |o: usize| z.get(o..o + 2).map(|x| u16::from_le_bytes([x[0], x[1]]) as usize);
    let rd32 = |o: usize| z.get(o..o + 4).map(|x| u32::from_le_bytes([x[0], x[1], x[2], x[3]]) as usize);
    let eocd = (0..z.len().saturating_sub(21)).rev().find(|&i| rd32(i) == Some(0x0605_4b50))?;
    let (cnt, mut p) = (rd16(eocd + 10)?, rd32(eocd + 16)?);
    for _ in 0..cnt {
        if rd32(p)? != 0x0201_4b50 { return None; }
        let (method, csize, nlen, xlen, clen, off) = (rd16(p + 10)?, rd32(p + 20)?, rd16(p + 28)?, rd16(p + 30)?, rd16(p + 32)?, rd32(p + 42)?);
        let name = z.get(p + 46..p + 46 + nlen)?;
        if name == want.as_bytes() {
            let ds = off + 30 + rd16(off + 26)? + rd16(off + 28)?;
            let data = z.get(ds..ds + csize)?;
            return match method {
                0 => Some(data.to_vec()),
                8 => { use std::io::Read; let mut v = Vec::new(); flate2::read::DeflateDecoder::new(data).read_to_end(&mut v).ok()?; Some(v) }
                _ => None,
            };
        }
        p += 46 + nlen + xlen + clen;
    }
    None
}

/// docx の本文を取り出す(段落=1行、w:tab=タブ、w:br=改行)。
pub fn from_docx(z: &[u8]) -> Option<String> {
    let x = String::from_utf8(zip_entry(z, "word/document.xml")?).ok()?;
    let (mut out, mut i) = (String::new(), 0usize);
    let mut in_t = false;
    while let Some(lt) = x[i..].find('<') {
        let text = &x[i..i + lt];
        if in_t {
            out.push_str(&text.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&amp;", "&"));
        }
        let gt = x[i + lt..].find('>')? + i + lt;
        let tag = &x[i + lt + 1..gt];
        let nm = tag.split(|c: char| c.is_whitespace() || c == '/').next().unwrap_or("");
        match nm {
            "w:t" => in_t = !tag.ends_with('/'),
            "" if tag.starts_with("/w:t") && tag.len() == 4 => in_t = false,
            "w:tab" => out.push('\t'),
            "w:br" | "w:cr" => out.push('\n'),
            _ => {}
        }
        if tag == "/w:t" { in_t = false; }
        if tag == "/w:p" { out.push('\n'); }
        i = gt + 1;
    }
    Some(out)
}

#[cfg(test)]
mod docx_tests {
    #[test]
    fn docx_roundtrip() {
        let t = "日本語 <a>&b\n①テスト\n";
        assert_eq!(super::from_docx(&super::to_docx(t)).unwrap(), t);
    }
}

/// 富士通 FM-7 系 F-BASIC(Disk BASIC)のディスク(2D、256バイト×16セクタ、平らな像)からファイルを取り出す。
/// 配置は yas-sim/floppy_image_library_d88_d77(Apache-2.0)の記述に従う:
/// FAT=LBA 32(C1 H0 R1)の 6 バイト目から 1 クラスタ 1 バイト、ディレクトリ=LBA 35 から 28 セクタ・1件32バイト、
/// クラスタ0=トラック4(LBA 64)、1クラスタ=8セクタ、0xC0〜0xC7=最終(使用セクタ数-1)、0xFD=最終で0セクタ。
pub fn extract_fbasic(img: &[u8], out: &std::path::Path) -> Result<Vec<String>, String> {
    const SS: usize = 256;
    let sec = |lba: usize| img.get(lba * SS..lba * SS + SS);
    let fat = sec(32).ok_or("FAT が無い / no FAT")?;
    let mut rep = Vec::new();
    for s in 0..28 {
        let Some(d) = sec(35 + s) else { break };
        for e in d.chunks(32) {
            let (name, ty, asc, rnd, top) = (&e[0..8], e[11], e[12], e[13], e[14] as usize);
            if name[0] == 0 || name[0] == 0xff { continue; }
            if ty > 2 || !matches!(asc, 0 | 0xff) || !matches!(rnd, 0 | 0xff) || top > 151 { continue; }
            let (mut data, mut c, mut guard) = (Vec::new(), top, 0);
            loop {
                guard += 1;
                if guard > 160 { return Err("FAT が循環 / FAT loop".into()); }
                let nx = fat[5 + c];
                let used = match nx { 0..=0x97 => 8, 0xc0..=0xc7 => (nx & 0x0f) as usize + 1, 0xfd => 0, _ => return Err(format!("FAT が不正 {nx:#x} / bad FAT")) };
                let base = 64 + c * 8;
                for k in 0..used { data.extend_from_slice(sec(base + k).ok_or("像が短い / image too short")?); }
                if nx <= 0x97 { c = nx as usize } else { break }
            }
            let nm = sjis_to_utf8(name).0.trim_end().to_string();
            let ext = match (ty, asc) { (0, 0xff) | (1, 0xff) => "txt", (0, _) => "bas.bin", (1, _) => "dat", _ => "bin" };
            let fname = format!("{}.{}", nm.replace(['/', '\\', ':'], "_"), ext);
            let p = out.join(&fname);
            if p.exists() { rep.push(format!("{fname}\t既にあるので上書きせず / exists")); continue; }
            std::fs::create_dir_all(out).map_err(|e| e.to_string())?;
            std::fs::write(&p, &data).map_err(|e| e.to_string())?;
            rep.push(format!("{fname}\t種類 {ty}{}\t{} バイト", if asc == 0xff { " ASCII" } else { "" }, data.len()));
            if ty == 0 && asc == 0 {
                let tp = out.join(format!("{}.bas", nm.replace(['/', '\\', ':'], "_")));
                match fbasic_detokenize(&data) {
                    Some(t) if !tp.exists() => { std::fs::write(&tp, t).map_err(|e| e.to_string())?; rep.push(format!("{}\t中間コードを文字へ / detokenized", tp.display())); }
                    Some(_) => {}
                    None => rep.push(format!("{fname}\t保護つきなどで文字へ戻せず / not detokenized")),
                }
            }
        }
    }
    Ok(rep)
}

#[cfg(test)]
mod fbasic_tests {
    #[test]
    fn fbasic_two_clusters() {
        let mut img = vec![0xe5u8; 80 * 16 * 256];
        let fat = 32 * 256;
        for c in 0..152 { img[fat + 5 + c] = 0xff; }
        img[fat + 5 + 3] = 7;      // 3 -> 7
        img[fat + 5 + 7] = 0xc1;   // 7 は最終、2 セクタ使用
        let d = 35 * 256;
        img[d..d + 32].fill(0);
        img[d..d + 8].copy_from_slice(b"HELLO   ");
        img[d + 11] = 0; img[d + 12] = 0xff; img[d + 13] = 0; img[d + 14] = 3;
        img[d + 32] = 0; // 次は削除済み
        for k in (d + 64..d + 256).step_by(32) { img[k] = 0xff; }
        for s in 0..28 { if s > 0 { img[(35 + s) * 256] = 0xff; for k in (0..256).step_by(32) { img[(35 + s) * 256 + k] = 0xff; } } }
        img[(64 + 3 * 8) * 256] = b'A';
        img[(64 + 7 * 8 + 1) * 256] = b'Z';
        let dir = std::env::temp_dir().join(format!("pl2pl-fb-{}", std::process::id()));
        let r = super::extract_fbasic(&img, &dir).unwrap();
        assert_eq!(r.len(), 1, "{r:?}");
        let got = std::fs::read(dir.join("HELLO.txt")).unwrap();
        assert_eq!(got.len(), 10 * 256);
        assert_eq!(got[0], b'A');
        assert_eq!(got[9 * 256], b'Z');
        let _ = std::fs::remove_file(dir.join("HELLO.txt"));
        let _ = std::fs::remove_dir(&dir);
    }
}

fn fb_float(d: &[u8]) -> f64 {
    // [指数(上位ビット=仮数の符号)] + 仮数。yas-sim の decode_float/double と同じ解釈
    let mut e = (d[0] & 0x7f) as i32;
    if e & 0x40 != 0 { e = (e ^ 0x7f) - 1; }
    let mut m = 0u64;
    for (k, &b) in d[1..].iter().enumerate() { m = (m << 8) | if k == 0 { (b | 0x80) as u64 } else { b as u64 }; }
    let _ = d[0] & 0x80; // 符号(元実装は MSB を仮数へ戻すだけで負号を付けない)
    m as f64 / (1u64 << (8 * (d.len() - 1))) as f64 * 2f64.powi(e)
}

/// F-BASIC の中間コード(保護なし、先頭 0xFF)を文字の BASIC に戻す。
pub fn fbasic_detokenize(d: &[u8]) -> Option<String> {
    use crate::fbasic_ir::{IR, IR_FF};
    if d.first() != Some(&0xff) || d.len() < 3 { return None; }
    let kw = |t: &[(u8, &'static str)], c: u8| t.iter().find(|x| x.0 == c).map(|x| x.1);
    let (mut out, mut i) = (String::new(), 3usize);
    let mut bytes: Vec<u8> = Vec::new();
    let flush = |b: &mut Vec<u8>, o: &mut String| { if !b.is_empty() { o.push_str(&sjis_to_utf8(b).0); b.clear(); } };
    while i + 4 <= d.len() {
        if d[i] == 0 && d[i + 1] == 0 { break; } // リンク 0 = 終わり
        let ln = u16::from_be_bytes([d[i + 2], d[i + 3]]);
        i += 4;
        out.push_str(&ln.to_string());
        let mut first = true;
        let (mut in_str, mut rem) = (false, false);
        while i < d.len() && d[i] != 0 {
            let c = d[i];
            if in_str || rem {
                bytes.push(c);
                if c == b'"' && in_str { in_str = false; }
                i += 1; continue;
            }
            if c == b':' && first { i += 1; continue; }
            if c == 0xfe && i + 1 < d.len() {
                flush(&mut bytes, &mut out);
                let ty = d[i + 1];
                let n = match ty { 0x01 => 1, 0x02 | 0xf2 => 2, 0x04 => 4, 0x08 => 8, _ => 0 };
                let v = d.get(i + 2..i + 2 + n)?;
                let s = match ty {
                    0x01 => (v[0] as i8).to_string(),
                    0x02 => i16::from_be_bytes([v[0], v[1]]).to_string(),
                    0xf2 => u16::from_be_bytes([v[0], v[1]]).to_string(),
                    0x04 | 0x08 => { let f = fb_float(v); if f.fract() == 0.0 { format!("{}{}", f as i64, if ty == 4 { "!" } else { "#" }) } else { f.to_string() } }
                    _ => String::new(),
                };
                if first { out.push(' '); }
                out.push_str(&s);
                i += 2 + n; first = false; continue;
            }
            let k = if c == 0xff && i + 1 < d.len() { i += 1; kw(IR_FF, d[i]) } else if c >= 0x80 { kw(IR, c) } else { None };
            if first { out.push(' '); first = false; }
            match k {
                Some(w) => {
                    flush(&mut bytes, &mut out);
                    if (w == "'" || w == "ELSE") && out.ends_with(':') { out.pop(); }
                    out.push_str(w);
                    if w == "REM" || w == "'" { rem = true; }
                }
                None => { bytes.push(c); if c == b'"' { in_str = true; } }
            }
            i += 1;
        }
        flush(&mut bytes, &mut out);
        out.push('\n');
        i += 1;
    }
    Some(out)
}

#[cfg(test)]
mod detok_tests {
    #[test]
    fn detok_basic() {
        let ff = |w: &str| crate::fbasic_ir::IR.iter().find(|x| x.1 == w).unwrap().0;
        let mut p = vec![0xff, 0, 0];
        // 10 PRINT "A";12
        p.extend([0x12, 0x34, 0, 10, ff("PRINT"), b'"', b'A', b'"', b';', 0xfe, 0x01, 12, 0]);
        // 20 ' x
        p.extend([0x12, 0x40, 0, 20, b':', ff("'"), b' ', b'x', 0]);
        p.extend([0, 0]);
        assert_eq!(super::fbasic_detokenize(&p).unwrap(), "10 PRINT\"A\";12\n20 ' x\n");
        assert!(super::fb_float(&[0x81, 0x00, 0x00, 0x00]) == 1.0);
    }
}
