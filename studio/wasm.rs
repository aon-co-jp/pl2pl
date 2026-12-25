#[path = "../src/portable.rs"]
mod portable;
mod checks {
    use crate::portable::translate;
    include!("../src/portable_checks.rs");
    pub fn test(lang: &str, target: &str) -> Result<String, String> {
        check(lang, target).map(|_| "PASS".to_owned())
    }
}
use std::cell::RefCell;
thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<String> = const { RefCell::new(String::new()) };
}
#[no_mangle]
pub extern "C" fn reserve(n: usize) -> *mut u8 {
    if n > 1048576 {
        return std::ptr::null_mut();
    }
    INPUT.with(|b| {
        let mut v = b.borrow_mut();
        v.resize(n, 0);
        v.as_mut_ptr()
    })
}
#[no_mangle]
pub extern "C" fn run() -> usize {
    let result = INPUT.with(|b| {
        let b = b.borrow();
        let input = std::str::from_utf8(&b).map_err(|_| "UTF-8 required")?;
        let mut parts = input.splitn(4, '\n');
        let op = parts.next().ok_or("command")?;
        let from = parts.next().ok_or("language")?;
        let to = parts.next().ok_or("target")?;
        let src = parts.next().ok_or("source")?;
        match op {
            "test" => checks::test(from, to),
            "convert" => portable::translate(from, to, src),
            _ => Err("unknown command".into()),
        }
    });
    OUTPUT.with(|b| {
        let mut out = b.borrow_mut();
        *out = match result {
            Ok(s) => format!("+{s}"),
            Err(e) => format!("-{e}"),
        };
        out.len()
    })
}
#[no_mangle]
pub extern "C" fn result() -> *const u8 {
    OUTPUT.with(|b| b.borrow().as_ptr())
}
