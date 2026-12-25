//! Browser wrapper. Only UTF-8 source buffers enter the converter.
#![allow(dead_code)]
#![forbid(unsafe_op_in_unsafe_fn)]
#[path = "../../src/basic2rust.rs"]
mod basic2rust;
#[path = "../../src/c2rust.rs"]
mod c2rust;
#[path = "../../src/cs2rust.rs"]
mod cs2rust;
#[path = "../../src/cxx.rs"]
mod cxx;
#[path = "../../src/emit_go.rs"]
mod emit_go;
#[path = "../../src/emit_py.rs"]
mod emit_py;
#[path = "../../src/f2c.rs"]
mod f2c;
#[path = "../../src/f2rust.rs"]
mod f2rust;
#[path = "../../src/fs2rust.rs"]
mod fs2rust;
#[path = "../../src/go2rust.rs"]
mod go2rust;
#[path = "../../src/gotype.rs"]
mod gotype;
#[path = "../../src/i18n.rs"]
mod i18n;
#[path = "../../src/js2rust.rs"]
mod js2rust;
#[path = "../../src/mojo_struct.rs"]
mod mojo_struct;
#[path = "../../src/portable.rs"]
mod portable;
#[path = "../../src/mini.rs"]
mod mini;
#[path = "../../src/preflight.rs"]
mod preflight;
#[path = "../../src/py2rust.rs"]
mod py2rust;
#[path = "../../src/util.rs"]
mod util;
#[path = "../../src/vba.rs"]
mod vba;
#[path = "../../src/vcpp.rs"]
mod vcpp;
use std::cell::RefCell;

#[no_mangle]
pub extern "C" fn count_lines() -> usize {
    DATA.with_borrow(|b| open_cpu::count_byte(b, b'\n') + 1)
}
#[no_mangle]
pub extern "C" fn estimate_mib(total: u32, largest: u32, count: u32, lines: u32) -> u32 {
    preflight::estimate(
        total.into(),
        largest.into(),
        count.into(),
        lines.into(),
        true,
    ) as u32
}
const MEMORY: [(&str, &str, &str); 10] = [
    ("mem-fortran", "mem-fortran-rust", "f90"),
    ("mem-fortran", "mem-rust", "rs"),
    ("mem-fortran", "rmojo", "mojo"),
    ("mem-fortran-rust", "mem-fortran", "f90"),
    ("mem-fortran-rust", "mem-rust", "rs"),
    ("mem-fortran-rust", "rmojo", "mojo"),
    ("mem-rust", "mem-fortran", "f90"),
    ("mem-rust", "mem-fortran-rust", "f90"),
    ("rmojo", "mem-fortran", "f90"),
    ("rmojo", "mem-fortran-rust", "f90"),
];
thread_local! { static DATA: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }

// The JS worker owns one instance. Pointers expire on the next resizing call.
#[no_mangle]
pub extern "C" fn reserve_source(len: usize) -> *mut u8 {
    DATA.with_borrow_mut(|b| {
        b.resize(len, 0);
        b.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    DATA.with_borrow(|b| b.as_ptr())
}
#[no_mangle]
pub extern "C" fn convert(mode: u32) -> usize {
    DATA.with_borrow_mut(|b| {
        let (name, src) = std::str::from_utf8(b).unwrap().split_once('\n').unwrap();
        let mut notes = Vec::new();
        let files = match mode {
            0 => c2rust::convert(src, name, &mut notes),
            1 => py2rust::convert(src, name, &mut notes),
            2 => emit_py::c2py(src, name, &mut notes),
            3 => emit_py::rust2py(src, name, &mut notes),
            4 => basic2rust::convert_dialect(src, name, &mut notes, "default"),
            5 => f2c::convert(src, name, &mut notes),
            6 => mini::c2f(src, name, &mut notes),
            7 => cxx::c2cpp(src, name, &mut notes),
            8 => cxx::cpp2c(src, name, &mut notes),
            9 => mini::rust2c(src, name, &mut notes),
            10 => mini::rust2f(src, name, &mut notes),
            11 => emit_go::c2go(src, name, &mut notes),
            12 => emit_go::rust2go(src, name, &mut notes),
            13 => vba::convert(src, name, &mut notes),
            14 => f2rust::convert(src, name, &mut notes),
            15 => go2rust::convert(src, name, &mut notes),
            16 => cs2rust::convert(src, name, &mut notes),
            17 => fs2rust::convert(src, name, &mut notes),
            18 => vcpp::convert(src, name, &mut notes),
            19 => js2rust::convert(src, name, &mut notes),
            20..=29 => {
                let (from, to, extension) = MEMORY[mode as usize - 20];
                let stem = name.rsplit_once('.').map(|p| p.0).unwrap_or(name);
                match portable::translate(from, to, src) {
                    Ok(text) => vec![(format!("{stem}.{extension}"), text)],
                    Err(error) => {
                        notes.push(error);
                        Vec::new()
                    }
                }
            }
            100 => {
                // Header is supplied locally by the interface, separate from source text.
                let mut parts = src.splitn(4, '\n');
                let (Some(from), Some(to), Some(ext), Some(body)) =
                    (parts.next(), parts.next(), parts.next(), parts.next())
                else { return 0; };
                let stem = name.rsplit_once('.').map(|p| p.0).unwrap_or(name);
                match portable::translate(from, to, body) {
                    Ok(text) => portable::java_views::bundle(to, stem, ext, text),
                    Err(error) => {
                        notes.push(error);
                        Vec::new()
                    }
                }
            }
            _ => return 0,
        };
        let runtime = if mode == 13 { Some(vba::RUNTIME) } else { None };
        *b = serde_json::to_vec(&(files, notes, runtime)).unwrap();
        b.len()
    })
}
