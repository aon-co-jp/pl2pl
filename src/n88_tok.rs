//! N88-BASIC(NEC PC-8801)の保存ファイル(中間コード)を文字の BASIC へ戻す。
//! 語の番号は公開されている変換ツール mumriks/b2an88b(Ruby)の表を読んで事実の一覧として起こした(コードは写していない)。
//! 構造: 行ごとに リンク(2) 行番号(2) 本体 00。リンクが 0000 で終わり。0x80〜0xFE が文の語、0xFF の次が関数の語。
//! 数値: 0B=8進2バイト 0C=16進2バイト 0E/1C=整数2バイト 0F=1バイト 11〜1A=0〜9 1B=10 1D=単精度(MBF4) 1F=倍精度(MBF8)。

const ST: &[&str] = &[
    "END",
    "FOR",
    "NEXT",
    "DATA",
    "INPUT",
    "DIM",
    "READ",
    "LET",
    "GOTO",
    "RUN",
    "IF",
    "RESTORE",
    "GOSUB",
    "RETURN",
    "REM",
    "STOP",
    "PRINT",
    "CLEAR",
    "LIST",
    "NEW",
    "ON",
    "WAIT",
    "DEF",
    "POKE",
    "CONT",
    "OUT",
    "LPRINT",
    "LLIST",
    "CONSOLE",
    "WIDTH",
    "ELSE",
    "TRON",
    "TROFF",
    "SWAP",
    "ERASE",
    "EDIT",
    "ERROR",
    "RESUME",
    "DELETE",
    "AUTO",
    "RENUM",
    "DEFSTR",
    "DEFINT",
    "DEFSNG",
    "DEFDBL",
    "LINE",
    "WHILE",
    "WEND",
    "CALL",
    "",
    "",
    "",
    "WRITE",
    "COMMON",
    "CHAIN",
    "OPTION",
    "RANDOMIZE",
    "DSKO$",
    "OPEN",
    "FIELD",
    "GET",
    "PUT",
    "SET",
    "CLOSE",
    "LOAD",
    "MERGE",
    "FILES",
    "NAME",
    "KILL",
    "LSET",
    "RSET",
    "SAVE",
    "LFILES",
    "MON",
    "COLOR",
    "CIRCLE",
    "COPY",
    "CLS",
    "PSET",
    "PRESET",
    "PAINT",
    "TERM",
    "SCREEN",
    "BLOAD",
    "BSAVE",
    "LOCATE",
    "BEEP",
    "ROLL",
    "HELP",
    "",
    "KANJI",
    "TO",
    "THEN",
    "TAB(",
    "STEP",
    "USR",
    "FN",
    "SPC(",
    "NOT",
    "ERL",
    "ERR",
    "STRING$",
    "USING",
    "INSTR",
    "'",
    "VARPTR",
    "ATTR$",
    "DSKI$",
    "SRQ",
    "OFF",
    "INKEY$",
    ">",
    "=",
    "<",
    "+",
    "-",
    "*",
    "/",
    "^",
    "AND",
    "OR",
    "XOR",
    "EQV",
    "IMP",
    "MOD",
    "\\",
]; // 0x81 から
const FN1: &[&str] = &[
    "LEFT$", "RIGHT$", "MID$", "SGN", "INT", "ABS", "SQR", "RND", "SIN", "LOG", "EXP", "COS",
    "TAN", "ATN", "FRE", "INP", "POS", "LEN", "STR$", "VAL", "ASC", "CHR$", "PEEK", "SPACE$",
    "OCT$", "HEX$", "LPOS", "CINT", "CSNG", "CDBL", "FIX", "CVI", "CVS", "CVD", "EOF", "LOC",
    "LOF", "FPOS", "MKI$", "MKS$", "MKD$",
]; // 0xFF 0x81 から
const FN2: &[&str] = &[
    "DSKF", "VIEW", "WINDOW", "POINT", "CSRLIN", "MAP", "SEARCH", "MOTOR", "PEN", "DATE$", "COM",
    "KEY", "TIME$", "WBYTE", "RBYTE", "POLL", "ISET", "IEEE", "IRESET", "STATUS", "CMD",
]; // 0xFF 0xD0 から

fn func(k: u8) -> Option<&'static str> {
    match k {
        0x81..=0xa9 => FN1.get((k - 0x81) as usize).copied(),
        0xd0..=0xe4 => FN2.get((k - 0xd0) as usize).copied(),
        _ => None,
    }
}

/// MBF(Microsoft Binary Format): 末尾が指数(0 なら 0)、その前が符号+仮数(リトルエンディアン)。
fn mbf(d: &[u8], digits: usize) -> String {
    let e = d[d.len() - 1];
    if e == 0 {
        return "0".into();
    }
    let m = &d[..d.len() - 1];
    let neg = m[m.len() - 1] & 0x80 != 0;
    let mut mant: u64 = 0;
    for (i, b) in m.iter().enumerate() {
        let b = if i == m.len() - 1 { b & 0x7f } else { *b };
        mant |= (b as u64) << (8 * i);
    }
    let total = (m.len() * 8 - 1) as i32; // 暗黙の1を足した 2^total が 1.0 に当たる
    let val = (mant | (1u64 << total)) as f64 / 2f64.powi(total) * 2f64.powi(e as i32 - 129);
    let val = if neg { -val } else { val };
    let s = format!("{:.*e}", digits - 1, val);
    let f: f64 = s.parse().unwrap_or(val);
    let mut t = format!("{f}");
    if t.contains('.') {
        t = t.trim_end_matches('0').trim_end_matches('.').to_string();
    }
    if let Some(r) = t.strip_prefix("0.") {
        t = format!(".{r}");
    }
    if let Some(r) = t.strip_prefix("-0.") {
        t = format!("-.{r}");
    }
    t
}

fn ch(b: u8) -> char {
    match b {
        0x20..=0x7e => b as char,
        0xa1..=0xdf => char::from_u32(0xff61 + (b - 0xa1) as u32).unwrap_or('\u{fffd}'),
        _ => '\u{fffd}',
    }
}

pub fn detokenize(d: &[u8]) -> Option<String> {
    if d.len() < 5 || d[0] == 0xff && d[1] == 0xff {
        return None;
    }
    let (mut out, mut i) = (String::new(), 0usize);
    let mut lines = 0;
    while i + 4 <= d.len() {
        if d[i] == 0 && d[i + 1] == 0 {
            break;
        }
        let ln = u16::from_le_bytes([d[i + 2], d[i + 3]]);
        i += 4;
        out.push_str(&format!("{ln} "));
        let (mut in_str, mut rem, mut data) = (false, false, false);
        while i < d.len() && d[i] != 0 {
            let c = d[i];
            if rem {
                out.push(ch(c));
                i += 1;
                continue;
            }
            if in_str {
                out.push(ch(c));
                if c == b'"' {
                    in_str = false;
                }
                i += 1;
                continue;
            }
            if data {
                if c == b':' {
                    data = false;
                } else {
                    out.push(ch(c));
                    i += 1;
                    continue;
                }
            }
            match c {
                b'"' => {
                    in_str = true;
                    out.push('"');
                    i += 1;
                }
                b':' if d.get(i + 1) == Some(&0x8f) && d.get(i + 2) == Some(&0xe9) => {
                    out.push('\'');
                    rem = true;
                    i += 3;
                }
                b':' if d.get(i + 1) == Some(&0x9f) => {
                    out.push_str("ELSE");
                    i += 2;
                }
                0x0b | 0x0c | 0x0d | 0x0e | 0x1c => {
                    let v = u16::from_le_bytes([*d.get(i + 1)?, *d.get(i + 2)?]);
                    out.push_str(&match c {
                        0x0b => format!("&O{v:o}"),
                        0x0c => format!("&H{v:X}"),
                        0x0d => format!("{v:04X}H"),
                        0x1c => (v as i16).to_string(),
                        _ => v.to_string(),
                    });
                    i += 3;
                }
                0x0f => {
                    out.push_str(&d.get(i + 1)?.to_string());
                    i += 2;
                }
                0x11..=0x1a => {
                    out.push_str(&(c - 0x11).to_string());
                    i += 1;
                }
                0x1b => {
                    out.push_str("10");
                    i += 1;
                }
                0x1d => {
                    out.push_str(&mbf(d.get(i + 1..i + 5)?, 7));
                    i += 5;
                }
                0x1f => {
                    out.push_str(&mbf(d.get(i + 1..i + 9)?, 16));
                    out.push('#');
                    i += 9;
                }
                0xff => {
                    let k = *d.get(i + 1)?;
                    out.push_str(func(k).unwrap_or("?"));
                    i += 2;
                }
                0x81..=0xfe => {
                    let w = ST[(c - 0x81) as usize];
                    out.push_str(w);
                    if w == "REM" || w == "'" {
                        rem = true;
                    }
                    if w == "DATA" {
                        data = true;
                    }
                    i += 1;
                }
                _ => {
                    out.push(ch(c));
                    i += 1;
                }
            }
        }
        out.push('\n');
        lines += 1;
        i += 1;
    }
    if lines == 0 {
        None
    } else {
        Some(out)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn n88_basic() {
        // 手で組んだ中間コード: 10 FORI=1TO3:PRINTI;:NEXT / 20 A=1.5:PRINTLEN("AB"):'x
        let mut p: Vec<u8> = vec![];
        p.extend([
            1, 0, 10, 0, 0x82, b'I', 0xf1, 0x12, 0xdc, 0x14, b':', 0x91, b'I', b';', b':', 0x83, 0,
        ]);
        p.extend([
            1, 0, 20, 0, b'A', 0xf1, 0x1d, 0x00, 0x00, 0x40, 0x81, b':', 0x91, 0xff, 0x92, b'(',
            b'"', b'A', b'B', b'"', b')', b':', 0x8f, 0xe9, b'x', 0,
        ]);
        p.extend([0, 0]);
        assert_eq!(
            super::detokenize(&p).unwrap(),
            "10 FORI=1TO3:PRINTI;:NEXT\n20 A=1.5:PRINTLEN(\"AB\")'x\n"
        );
    }
}
