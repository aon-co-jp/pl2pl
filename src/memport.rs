//! A strict two-buffer subset shared by RMojo, Python and Rust.
//! Templates bind single-letter names or unsigned decimal constants only.
const NAMES: [&str; 10] = [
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
];
const OPS: [[&str; 10]; 8] = [
    [
        "$d = rmem.alloc($n)",
        "$d = bytearray($n)",
        "let mut $d = vec![0u8; $n];",
        "int64_t $d = rmem_alloc($n);",
        "int64_t $d = rmem_alloc($n);",
        "long $d = RMem.Alloc($n);",
        "let $d = RMem.alloc($nL)",
        "$d = $ffi->rmem_alloc($n);",
        "my $$d = rmem_alloc($n);",
        "$d = RMem.rmem_alloc($n)",
    ],
    [
        "rmem.memset($d, $i, $v, $n)",
        "$d[$i:$i+$n] = bytes([$v]) * $n",
        "$d[$i..$i+$n].fill($v);",
        "rmem_memset($d, $i, $v, $n);",
        "rmem_memset($d, $i, $v, $n);",
        "RMem.Memset($d, $i, $v, $n);",
        "RMem.memset($d, $iL, $vL, $nL)",
        "$ffi->rmem_memset($d, $i, $v, $n);",
        "rmem_memset($$d, $i, $v, $n);",
        "RMem.rmem_memset($d, $i, $v, $n)",
    ],
    [
        "rmem.memcpy($d, $i, $s, $j, $n)",
        "$d[$i:$i+$n] = $s[$j:$j+$n]",
        "$d[$i..$i+$n].copy_from_slice(&$s[$j..$j+$n]);",
        "rmem_memcpy($d, $i, $s, $j, $n);",
        "rmem_memcpy($d, $i, $s, $j, $n);",
        "RMem.Memcpy($d, $i, $s, $j, $n);",
        "RMem.memcpy($d, $iL, $s, $jL, $nL)",
        "$ffi->rmem_memcpy($d, $i, $s, $j, $n);",
        "rmem_memcpy($$d, $i, $$s, $j, $n);",
        "RMem.rmem_memcpy($d, $i, $s, $j, $n)",
    ],
    [
        "rmem.memmove($d, $i, $d, $j, $n)",
        "$d[$i:$i+$n] = $d[$j:$j+$n].copy()",
        "$d.copy_within($j..$j+$n, $i);",
        "rmem_memmove($d, $i, $d, $j, $n);",
        "rmem_memmove($d, $i, $d, $j, $n);",
        "RMem.Memmove($d, $i, $d, $j, $n);",
        "RMem.memmove($d, $iL, $d, $jL, $nL)",
        "$ffi->rmem_memmove($d, $i, $d, $j, $n);",
        "rmem_memmove($$d, $i, $$d, $j, $n);",
        "RMem.rmem_memmove($d, $i, $d, $j, $n)",
    ],
    [
        "print(rmem.memcmp($d, $i, $s, $j, $n))",
        "print(($d[$i:$i+$n] > $s[$j:$j+$n]) - ($d[$i:$i+$n] < $s[$j:$j+$n]))",
        r#"println!("{}", $d[$i..$i+$n].cmp(&$s[$j..$j+$n]) as i8);"#,
        r#"printf("%lld\n", (long long)rmem_memcmp($d, $i, $s, $j, $n));"#,
        r#"std::cout << rmem_memcmp($d, $i, $s, $j, $n) << '\n';"#,
        "Console.WriteLine(RMem.Memcmp($d, $i, $s, $j, $n));",
        "printfn \"%d\" (RMem.memcmp($d, $iL, $s, $jL, $nL))",
        "echo $ffi->rmem_memcmp($d, $i, $s, $j, $n), PHP_EOL;",
        "print rmem_memcmp($$d, $i, $$s, $j, $n), \"\\n\";",
        "puts RMem.rmem_memcmp($d, $i, $s, $j, $n)",
    ],
    [
        "print(rmem.get($d, $i))",
        "print($d[$i])",
        r#"println!("{}", $d[$i]);"#,
        r#"printf("%lld\n", (long long)rmem_get($d, $i));"#,
        r#"std::cout << rmem_get($d, $i) << '\n';"#,
        "Console.WriteLine(RMem.Get($d, $i));",
        "printfn \"%d\" (RMem.get($d, $iL))",
        "echo $ffi->rmem_get($d, $i), PHP_EOL;",
        "print rmem_get($$d, $i), \"\\n\";",
        "puts RMem.rmem_get($d, $i)",
    ],
    [
        "rmem.write_u32_le($d, $i, $v)",
        "$d[$i:$i+4] = ($v).to_bytes(4, 'little')",
        "$d[$i..$i+4].copy_from_slice(&$v_u32.to_le_bytes());",
        "rmem_write_u32_le($d, $i, $v);",
        "rmem_write_u32_le($d, $i, $v);",
        "RMem.WriteU32Le($d, $i, $v);",
        "RMem.write_u32_le($d, $iL, $vL)",
        "$ffi->rmem_write_u32_le($d, $i, $v);",
        "rmem_write_u32_le($$d, $i, $v);",
        "RMem.rmem_write_u32_le($d, $i, $v)",
    ],
    [
        "print(rmem.read_u32_le($d, $i))",
        "print(int.from_bytes($d[$i:$i+4], 'little'))",
        r#"println!("{}", u32::from_le_bytes($d[$i..$i+4].try_into().unwrap()));"#,
        r#"printf("%lld\n", (long long)rmem_read_u32_le($d, $i));"#,
        r#"std::cout << rmem_read_u32_le($d, $i) << '\n';"#,
        "Console.WriteLine(RMem.ReadU32Le($d, $i));",
        "printfn \"%d\" (RMem.read_u32_le($d, $iL))",
        "echo $ffi->rmem_read_u32_le($d, $i), PHP_EOL;",
        "print rmem_read_u32_le($$d, $i), \"\\n\";",
        "puts RMem.rmem_read_u32_le($d, $i)",
    ],
];

type Bindings = std::collections::BTreeMap<char, String>;

// Explicitly recognize only the canonical raw-pointer spellings used for C's
// memcpy/memmove/memset. The converter lowers them to checked slice methods.
const RUST_PTR: [(usize, &str); 3] = [
    (1, "unsafe { std::ptr::write_bytes($d.as_mut_ptr().add($i), $v, $n); }"),
    (2, "unsafe { std::ptr::copy_nonoverlapping($s.as_ptr().add($j), $d.as_mut_ptr().add($i), $n); }"),
    (3, "unsafe { std::ptr::copy($d.as_ptr().add($j), $d.as_mut_ptr().add($i), $n); }"),
];

fn parse(pattern: &str, mut line: &str) -> Option<Bindings> {
    let mut args = Bindings::new();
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
            let n = line.bytes().take_while(u8::is_ascii_digit).count();
            let (digits, rest) = line.split_at(n);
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

pub(super) fn handles(key: &str) -> bool {
    NAMES.contains(&key)
}

pub(super) fn convert(from: &str, to: &str, src: &str) -> Result<String, String> {
    let id = |key: &str| {
        NAMES
            .iter()
            .position(|&s| s == key)
            .ok_or("Use rmojo, mem-python, mem-rust, mem-c or mem-cpp")
    };
    let (from, to) = (id(from)?, id(to)?);
    let mut body: Vec<&str> = src.trim().lines().collect();
    if from == 0 && body.first().copied() == Some("import rmem") {
        body.remove(0);
    } else if from == 0 {
        return Err("Expected import rmem".into());
    }
    if from == 2 {
        if body.first().copied() != Some("fn main() {") || body.last().copied() != Some("}") {
            return Err("Expected fn main() wrapper".into());
        }
        body.remove(0);
        body.pop();
    }
    if from >= 3 {
        let start = body.iter().position(|line| {
            line.trim().ends_with("PL2PL-MEM-BODY */") || line.trim().ends_with("PL2PL-MEM-BODY")
        });
        let end = body.iter().position(|line| {
            line.trim().ends_with("PL2PL-MEM-END */") || line.trim().ends_with("PL2PL-MEM-END")
        });
        let (Some(start), Some(end)) = (start, end) else {
            return Err("Expected generated C/C++ memory body markers".into());
        };
        if end <= start {
            return Err("Invalid C/C++ memory body markers".into());
        }
        body = body[start + 1..end].to_vec();
    }
    let mut out = match to {
        0 => "import rmem\n".to_owned(),
        1 => String::new(),
        2 => "fn main() {\n".to_owned(),
        3 => "#include <stdint.h>\n#include <stdio.h>\n#include \"rmojo_memory.h\"\nint main(void) {\n/* PL2PL-MEM-BODY */\n".to_owned(),
        4 => "#include <cstdint>\n#include <iostream>\n#include \"rmojo_memory.h\"\nint main() {\n/* PL2PL-MEM-BODY */\n".to_owned(),
        5 => "using System;\nusing System.Runtime.InteropServices;\nstatic class RMem { const string Lib = \"rmojo_memory\";\n[DllImport(Lib, CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_alloc\")] internal static extern long Alloc(long n);\n[DllImport(Lib, CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_memset\")] internal static extern long Memset(long h,long i,long v,long n);\n[DllImport(Lib, CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_memcpy\")] internal static extern long Memcpy(long d,long i,long s,long j,long n);\n[DllImport(Lib, CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_memmove\")] internal static extern long Memmove(long d,long i,long s,long j,long n);\n[DllImport(Lib, CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_memcmp\")] internal static extern long Memcmp(long a,long i,long b,long j,long n);\n[DllImport(Lib, CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_get\")] internal static extern long Get(long h,long i);\n[DllImport(Lib, CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_write_u32_le\")] internal static extern long WriteU32Le(long h,long i,long v);\n[DllImport(Lib, CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_read_u32_le\")] internal static extern long ReadU32Le(long h,long i); }\nclass Program { static void Main() { // PL2PL-MEM-BODY\n".to_owned(),
        6 => "open System\nopen System.Runtime.InteropServices\nmodule RMem =\n [<DllImport(\"rmojo_memory\", CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_alloc\")>] extern int64 alloc(int64 n)\n [<DllImport(\"rmojo_memory\", CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_memset\")>] extern int64 memset(int64 h,int64 i,int64 v,int64 n)\n [<DllImport(\"rmojo_memory\", CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_memcpy\")>] extern int64 memcpy(int64 d,int64 i,int64 s,int64 j,int64 n)\n [<DllImport(\"rmojo_memory\", CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_memmove\")>] extern int64 memmove(int64 d,int64 i,int64 s,int64 j,int64 n)\n [<DllImport(\"rmojo_memory\", CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_memcmp\")>] extern int64 memcmp(int64 a,int64 i,int64 b,int64 j,int64 n)\n [<DllImport(\"rmojo_memory\", CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_get\")>] extern int64 get(int64 h,int64 i)\n [<DllImport(\"rmojo_memory\", CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_write_u32_le\")>] extern int64 write_u32_le(int64 h,int64 i,int64 v)\n [<DllImport(\"rmojo_memory\", CallingConvention=CallingConvention.Cdecl, EntryPoint=\"rmem_read_u32_le\")>] extern int64 read_u32_le(int64 h,int64 i)\n// PL2PL-MEM-BODY\n".to_owned(),
        7 => "<?php\n$ffi = FFI::cdef(\"long long rmem_alloc(long long); long long rmem_free(long long); long long rmem_memset(long long,long long,long long,long long); long long rmem_memcpy(long long,long long,long long,long long,long long); long long rmem_memmove(long long,long long,long long,long long,long long); long long rmem_memcmp(long long,long long,long long,long long,long long); long long rmem_get(long long,long long); long long rmem_write_u32_le(long long,long long,long long); long long rmem_read_u32_le(long long,long long);\", getenv('RMEM_LIBRARY') ?: 'librmojo_memory.so');\n/* PL2PL-MEM-BODY */\n".to_owned(),
        8 => "use strict;\nuse warnings;\nuse FFI::Platypus 2.00;\nmy $ffi=FFI::Platypus->new(api=>2); $ffi->lib($ENV{RMEM_LIBRARY} // 'librmojo_memory.so');\n$ffi->attach(rmem_alloc=>['sint64']=>'sint64'); $ffi->attach(rmem_memset=>['sint64','sint64','sint64','sint64']=>'sint64'); $ffi->attach(rmem_memcpy=>['sint64','sint64','sint64','sint64','sint64']=>'sint64'); $ffi->attach(rmem_memmove=>['sint64','sint64','sint64','sint64','sint64']=>'sint64'); $ffi->attach(rmem_memcmp=>['sint64','sint64','sint64','sint64','sint64']=>'sint64'); $ffi->attach(rmem_get=>['sint64','sint64']=>'sint64'); $ffi->attach(rmem_write_u32_le=>['sint64','sint64','sint64']=>'sint64'); $ffi->attach(rmem_read_u32_le=>['sint64','sint64']=>'sint64');\n# PL2PL-MEM-BODY\n".to_owned(),
        9 => "require 'fiddle/import'\nmodule RMem; extend Fiddle::Importer; dlload ENV.fetch('RMEM_LIBRARY','librmojo_memory.so');\nextern 'long long rmem_alloc(long long)'\nextern 'long long rmem_memset(long long,long long,long long,long long)'\nextern 'long long rmem_memcpy(long long,long long,long long,long long,long long)'\nextern 'long long rmem_memmove(long long,long long,long long,long long,long long)'\nextern 'long long rmem_memcmp(long long,long long,long long,long long,long long)'\nextern 'long long rmem_get(long long,long long)'\nextern 'long long rmem_write_u32_le(long long,long long,long long)'\nextern 'long long rmem_read_u32_le(long long,long long)'\nend\n# PL2PL-MEM-BODY\n".to_owned(),
        _ => unreachable!(),
    };
    let mut sizes = std::collections::BTreeMap::new();
    for (idx, raw) in body.into_iter().enumerate() {
        let err = || {
            format!(
                "Line {}: unsupported or invalid buffer operation",
                idx + 1 + usize::from(from != 1)
            )
        };
        let line = if from == 2 || from >= 3 {
            raw.trim_start()
        } else {
            raw
        };
        let normalized_line = match from {
            7 => line
                .replace("$ffi->", "ffi->")
                .replace("$a", "a")
                .replace("$b", "b"),
            8 => line.replace("$a", "a").replace("$b", "b"),
            _ => line.to_owned(),
        };
        let found = OPS
            .iter()
            .enumerate()
            .find_map(|(i, row)| {
                let pattern = match from {
                    7 => row[from].replace("$ffi->", "ffi->"),
                    8 => row[from].replace("$$d", "$d").replace("$$s", "$s"),
                    _ => row[from].to_owned(),
                };
                parse(&pattern, &normalized_line).map(|a| (i, a))
            })
            .or_else(|| {
                (from == 2)
                    .then(|| {
                        RUST_PTR
                            .iter()
                            .find_map(|(op, pattern)| parse(pattern, line).map(|args| (*op, args)))
                    })
                    .flatten()
            })
            .ok_or_else(err)?;
        let (op, args) = found;
        let num = |c| {
            args.get(&c)
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0)
        };
        let d = args[&'d'].clone();
        let s = args.get(&'s').unwrap_or(&d);
        let n = match op {
            5 => 1,
            6 | 7 => 4,
            _ => num('n'),
        };
        if op == 0 {
            if n > 20_000_000 || sizes.insert(d.clone(), n).is_some() {
                return Err(err());
            }
        } else if num('i') + n > *sizes.get(&d).ok_or_else(err)?
            || (matches!(op, 2..=4) && num('j') + n > *sizes.get(s).ok_or_else(err)?)
            || (op == 1 && num('v') > 255)
            || (op == 2 && *s == d && num('i') < num('j') + n && num('j') < num('i') + n)
        {
            return Err(err());
        }
        let mut target = if op == 2 && *s == d && to == 2 {
            "$d.copy_within($j..$j+$n, $i);".to_owned()
        } else {
            OPS[op][to].to_owned()
        };
        if to == 7 {
            // Escape marker variables so replacement keeps PHP's `$` prefix.
            target = target.replace("$d", "$$d").replace("$s", "$$s");
        }
        for (key, value) in args {
            target = target.replace(&format!("${key}"), &value);
        }
        if to >= 2 && to != 6 {
            out.push_str("    ")
        }
        out.push_str(&target);
        out.push('\n');
    }
    if sizes.is_empty() {
        return Err("Missing buffer allocation".into());
    }
    if to == 2 {
        out.push_str("}\n")
    } else if (3..=4).contains(&to) {
        out.push_str("/* PL2PL-MEM-END */\nreturn 0;\n}\n")
    } else if to == 5 {
        out.push_str("// PL2PL-MEM-END\n} }\n")
    } else if to == 6 {
        out.push_str("// PL2PL-MEM-END\n")
    } else if to == 7 {
        out.push_str("/* PL2PL-MEM-END */\n?>\n")
    } else if to >= 8 {
        out.push_str("# PL2PL-MEM-END\n")
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let src = include_str!("../tests/buffers.mojo");
        for a in NAMES {
            for b in NAMES {
                let input = convert("rmojo", a, src).unwrap();
                let output = convert(a, b, &input).unwrap();
                assert_eq!(
                    convert(b, "rmojo", &output).unwrap(),
                    src.replace("\r\n", "\n")
                );
            }
        }
    }

    #[test]
    fn rust_low_level_pointer_forms_lower_to_checked_operations() {
        let src = include_str!("../tests/fixtures/buffers-raw-ptr.rs");
        let mojo = convert("mem-rust", "rmojo", src).unwrap();
        assert!(mojo.contains("rmem.memset(a, 0, 65, 8)"));
        assert!(mojo.contains("rmem.memcpy(b, 0, a, 0, 8)"));
        assert!(mojo.contains("rmem.memmove(b, 1, b, 0, 7)"));
        let python = convert("mem-rust", "mem-python", src).unwrap();
        assert!(python.contains("b[1:1+7] = b[0:0+7].copy()"));
    }
    #[test]
    fn php_output_preserves_variable_prefixes() {
        let php = convert("rmojo", "mem-php", include_str!("../tests/buffers.mojo")).unwrap();
        assert!(php.contains("$a = $ffi->rmem_alloc(8);"), "{php}");
        assert!(php.contains("$ffi->rmem_memcpy($b, 0, $a, 0, 8);"), "{php}");
    }
    #[test]
    fn reject() {
        for s in [
            "a[0:0+2] = bytes([256]) * 2",
            "a[0:1+2] = bytes([0]) * 2",
            "print(a[4])",
            "print(a[-1])",
            "a[0:0+2] = b[0:0+2]",
            "a[0:0+2] = a[1:1+2]",
            "a[0:0+4] = bytes([0]) * 3",
            "print(a[0]);print(a[1])",
        ] {
            assert!(
                convert("mem-python", "rmojo", &format!("a = bytearray(4)\n{s}")).is_err(),
                "{s}"
            );
        }
    }
}
