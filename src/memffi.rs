#[path = "memfortran.rs"]
mod fortran;
// Foreign-language memory snippets lowered through the checked integer-handle ABI.
type Args = std::collections::BTreeMap<char, String>;
const COBOL: [&str; 8] = [
    "call static \"rmem_alloc\" using by value $n returning $d.",
    "call static \"rmem_memset\" using by value $d by value $i by value $v by value $n returning result.",
    "call static \"rmem_memcpy\" using by value $d by value $i by value $s by value $j by value $n returning result.",
    "call static \"rmem_memmove\" using by value $d by value $i by value $d by value $j by value $n returning result.",
    "call static \"rmem_memcmp\" using by value $d by value $i by value $s by value $j by value $n returning result.",
    "call static \"rmem_get\" using by value $d by value $i returning result.",
    "call static \"rmem_write_u32_le\" using by value $d by value $i by value $v returning result.",
    "call static \"rmem_read_u32_le\" using by value $d by value $i returning result.",
];
const RMOJO: [&str; 8] = [
    "$d = rmem.alloc($n)",
    "rmem.memset($d, $i, $v, $n)",
    "rmem.memcpy($d, $i, $s, $j, $n)",
    "rmem.memmove($d, $i, $d, $j, $n)",
    "print(rmem.memcmp($d, $i, $s, $j, $n))",
    "print(rmem.get($d, $i))",
    "rmem.write_u32_le($d, $i, $v)",
    "print(rmem.read_u32_le($d, $i))",
];

pub(super) fn handles(lang: &str) -> bool {
    matches!(lang, "mem-cobol" | "mem-fortran" | "mem-fortran-rust")
}

fn parse(pattern: &str, mut line: &str) -> Option<Args> {
    let mut args = Args::new();
    let mut parts = pattern.split('$');
    line = line.strip_prefix(parts.next()?)?;
    for part in parts {
        let key = part.chars().next()?;
        let (value, rest) = if matches!(key, 'd' | 's') {
            if !line.starts_with(['a', 'b']) {
                return None;
            }
            line.split_at(1)
        } else {
            let count = line.bytes().take_while(u8::is_ascii_digit).count();
            let (digits, rest) = line.split_at(count);
            if digits.parse::<u32>().ok()?.to_string() != digits {
                return None;
            }
            (digits, rest)
        };
        if args
            .insert(key, value.to_owned())
            .is_some_and(|old| old != value)
        {
            return None;
        }
        line = rest.strip_prefix(&part[1..])?;
    }
    line.is_empty().then_some(args)
}

fn from_cobol(src: &str) -> Result<String, String> {
    let lines: Vec<_> = src.lines().collect();
    let start = lines
        .iter()
        .position(|line| line.trim() == "*> PL2PL-MEM-BODY")
        .ok_or("Expected generated COBOL memory body marker")?;
    let end = lines
        .iter()
        .position(|line| line.trim() == "*> PL2PL-MEM-END")
        .ok_or("Expected generated COBOL end marker")?;
    if end <= start {
        return Err("Invalid COBOL memory body markers".into());
    }
    let mut out = String::from("import rmem\n");
    for (idx, raw) in lines[start + 1..end].iter().enumerate() {
        let line = raw.trim().to_ascii_lowercase();
        if line == "display result." || line == "display result" {
            continue;
        }
        let (op, args) = COBOL
            .iter()
            .enumerate()
            .find_map(|(op, p)| parse(p, &line).map(|a| (op, a)))
            .ok_or_else(|| format!("COBOL line {}: unsupported memory operation", idx + 1))?;
        let mut text = RMOJO[op].to_owned();
        for (key, value) in args {
            text = text.replace(&format!("${key}"), &value);
        }
        out.push_str(&text);
        out.push('\n');
    }
    Ok(out)
}

fn to_cobol(src: &str) -> Result<String, String> {
    let mut lines = src.lines();
    if lines.next() != Some("import rmem") {
        return Err("Expected import rmem".into());
    }
    let mut out = String::from(">>SOURCE FORMAT FREE\nIDENTIFICATION DIVISION.\nPROGRAM-ID. MEMORY.\nDATA DIVISION.\nWORKING-STORAGE SECTION.\n01 a PIC S9(18) COMP-5.\n01 b PIC S9(18) COMP-5.\n01 result PIC S9(18) COMP-5.\nPROCEDURE DIVISION.\n*> PL2PL-MEM-BODY\n");
    for (idx, line) in lines.enumerate() {
        let (op, args) = RMOJO
            .iter()
            .enumerate()
            .find_map(|(op, p)| parse(p, line).map(|a| (op, a)))
            .ok_or_else(|| format!("RMojo line {}: unsupported memory operation", idx + 2))?;
        let mut text = COBOL[op].to_owned();
        for (key, value) in args {
            text = text.replace(&format!("${key}"), &value);
        }
        out.push_str("    ");
        out.push_str(&text);
        out.push('\n');
        if matches!(op, 4 | 5 | 7) {
            out.push_str("    display result\n");
        }
    }
    out.push_str("*> PL2PL-MEM-END\nSTOP RUN.\n");
    Ok(out)
}

pub(super) fn convert(from: &str, to: &str, src: &str) -> Result<String, String> {
    let canonical = if matches!(from, "mem-fortran" | "mem-fortran-rust") {
        fortran::decode(src, from == "mem-fortran-rust")?
    } else if from == "mem-cobol" {
        from_cobol(src)?
    } else {
        super::memport::convert(from, "rmojo", src)?
    };
    let canonical = super::memport::convert("rmojo", "rmojo", &canonical)?;
    if matches!(to, "mem-fortran" | "mem-fortran-rust") {
        fortran::emit(&canonical, to == "mem-fortran-rust")
    } else if to == "mem-cobol" {
        to_cobol(&canonical)
    } else {
        super::memport::convert("rmojo", to, &canonical)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cobol_and_all_memory_routes_round_trip() {
        let src = include_str!("../tests/buffers.mojo");
        for lang in [
            "rmojo",
            "mem-python",
            "mem-rust",
            "mem-c",
            "mem-cpp",
            "mem-csharp",
            "mem-fsharp",
            "mem-php",
            "mem-perl",
            "mem-ruby",
        ] {
            let source = super::super::memport::convert("rmojo", lang, src).unwrap();
            let cobol = convert(lang, "mem-cobol", &source).unwrap();
            assert_eq!(convert("mem-cobol", "rmojo", &cobol).unwrap(), src);
            assert!(convert("mem-cobol", lang, &cobol).is_ok());
        }
    }
}
