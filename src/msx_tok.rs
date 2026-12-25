//! MSX-BASIC の中間コードを文字の BASIC へ戻す。
//! 語の番号は MSX Red Book 第5章(ROM BASIC インタープリタ)の表に基づく(事実の一覧であり他者のコードは写していない)。
//! 照合: mc68-net/r8format の detok で同じバイト列を読ませ、出力が一致することを確認する。

const ST: &[&str] = &[
    "END", "FOR", "NEXT", "DATA", "INPUT", "DIM", "READ", "LET", "GOTO", "RUN", "IF", "RESTORE",
    "GOSUB", "RETURN", "REM", "STOP", "PRINT", "CLEAR", "LIST", "NEW", "ON", "WAIT", "DEF", "POKE",
    "CONT", "CSAVE", "CLOAD", "OUT", "LPRINT", "LLIST", "CLS", "WIDTH", "ELSE", "TRON", "TROFF",
    "SWAP", "ERASE", "ERROR", "RESUME", "DELETE", "AUTO", "RENUM", "DEFSTR", "DEFINT", "DEFSNG",
    "DEFDBL", "LINE", "OPEN", "FIELD", "GET", "PUT", "CLOSE", "LOAD", "MERGE", "FILES", "LSET",
    "RSET", "SAVE", "LFILES", "CIRCLE", "COLOR", "DRAW", "PAINT", "BEEP", "PLAY", "PSET", "PRESET",
    "SOUND", "SCREEN", "VPOKE", "SPRITE", "VDP", "BASE", "CALL", "TIME", "KEY", "MAX", "MOTOR",
    "BLOAD", "BSAVE", "DSKO$", "SET", "NAME", "KILL", "IPL", "COPY", "CMD", "LOCATE", "TO", "THEN",
    "TAB(", "STEP", "USR", "FN", "SPC(", "NOT", "ERL", "ERR", "STRING$", "USING", "INSTR", "'",
    "VARPTR", "CSRLIN", "ATTR$", "DSKI$", "OFF", "INKEY$", "POINT", ">", "=", "<", "+", "-", "*",
    "/", "^", "AND", "OR", "XOR", "EQV", "IMP", "MOD", "\\",
]; // 0x81 から
const FN: &[&str] = &[
    "LEFT$", "RIGHT$", "MID$", "SGN", "INT", "ABS", "SQR", "RND", "SIN", "LOG", "EXP", "COS",
    "TAN", "ATN", "FRE", "INP", "POS", "LEN", "STR$", "VAL", "ASC", "CHR$", "PEEK", "VPEEK",
    "SPACE$", "OCT$", "HEX$", "LPOS", "BIN$", "CINT", "CSNG", "CDBL", "FIX", "STICK", "STRIG",
    "PDL", "PAD", "DSKF", "FPOS", "CVI", "CVS", "CVD", "EOF", "LOC", "LOF", "MKI$", "MKS$", "MKD$",
]; // 0xFF 0x81 から

/// MSX の BCD 浮動小数(指数バイト: 上位ビット=符号、下位7ビット=10進指数+0x40、続いて BCD の仮数)
fn bcd(d: &[u8]) -> String {
    let neg = d[0] & 0x80 != 0;
    let e = (d[0] & 0x7f) as i32 - 0x40;
    let mut digits = String::new();
    for b in &d[1..] {
        digits.push(char::from(b'0' + (b >> 4)));
        digits.push(char::from(b'0' + (b & 0x0f)));
    }
    let digits = digits.trim_end_matches('0');
    if digits.is_empty() {
        return "0".into();
    }
    let s = if e <= 0 {
        format!(".{}{}", "0".repeat((-e) as usize), digits)
    } else if (e as usize) >= digits.len() {
        format!("{}{}", digits, "0".repeat(e as usize - digits.len()))
    } else {
        format!("{}.{}", &digits[..e as usize], &digits[e as usize..])
    };
    if neg {
        format!("-{s}")
    } else {
        s
    }
}

pub fn detokenize(d: &[u8]) -> Option<String> {
    if d.first() != Some(&0xff) {
        return None;
    }
    let (mut out, mut i) = (String::new(), 1usize);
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
                out.push(msx_char(c));
                i += 1;
                continue;
            }
            if in_str {
                out.push(msx_char(c));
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
                    out.push(msx_char(c));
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
                b':' if d.get(i + 1) == Some(&0x8f) && d.get(i + 2) == Some(&0xe6) => {
                    out.push('\'');
                    rem = true;
                    i += 3;
                }
                b':' if d.get(i + 1) == Some(&0xa1) => {
                    out.push_str("ELSE");
                    i += 2;
                }
                0x0b | 0x0c | 0x0d | 0x0e | 0x1c => {
                    let v = u16::from_le_bytes([*d.get(i + 1)?, *d.get(i + 2)?]);
                    out.push_str(&match c {
                        0x0b => format!("&O{v:o}"),
                        0x0c => format!("&H{v:X}"),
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
                0x1d => {
                    out.push_str(&bcd(d.get(i + 1..i + 5)?));
                    out.push('!');
                    i += 5;
                }
                0x1f => {
                    out.push_str(&bcd(d.get(i + 1..i + 9)?));
                    out.push('#');
                    i += 9;
                }
                0xff => {
                    let k = *d.get(i + 1)?;
                    out.push_str(FN.get((k as usize).checked_sub(0x81)?)?);
                    i += 2;
                }
                0x81..=0xfc => {
                    let w = ST[(c - 0x81) as usize];
                    out.push_str(w);
                    if w == "REM" {
                        rem = true;
                    }
                    if w == "DATA" {
                        data = true;
                    }
                    i += 1;
                }
                _ => {
                    out.push(c as char);
                    i += 1;
                }
            }
        }
        out.push('\n');
        i += 1;
    }
    Some(out)
}

/// 文字列・REM・DATA の中の1バイトを文字へ(日本版 MSX の半角カナ 0xA1〜0xDF は JIS X 0201、
/// それ以外の 0x80 以上は MSX 独自のグラフィック文字なので U+FFFD にして失われたことを示す)。
fn msx_char(b: u8) -> char {
    match b {
        0x20..=0x7e => b as char,
        0xa1..=0xdf => char::from_u32(0xff61 + (b - 0xa1) as u32).unwrap_or('\u{fffd}'),
        _ => '\u{fffd}',
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn msx_basic() {
        // 10 FORI=1TO3:PRINTI;:NEXT
        let mut p = vec![0xff];
        p.extend([
            0, 0x80, 10, 0, 0x82, b'I', 0xef, 0x12, 0xd9, 0x14, b':', 0x91, b'I', b';', b':', 0x83,
            0,
        ]);
        // 20 A=1.5:PRINT LEN("AB")'x
        p.extend([
            0, 0x80, 20, 0, b'A', 0xef, 0x1d, 0x41, 0x15, 0, 0, b':', 0x91, b' ', 0xff, 0x92, b'(',
            b'"', b'A', b'B', b'"', b')', b':', 0x8f, 0xe6, b'x', 0,
        ]);
        p.extend([0, 0]);
        assert_eq!(
            super::detokenize(&p).unwrap(),
            "10 FORI=1TO3:PRINTI;:NEXT\n20 A=1.5!:PRINT LEN(\"AB\")'x\n"
        );
    }
}
