//! Browser wrapper. Only UTF-8 source buffers enter the converter.
#![allow(dead_code)]
#![forbid(unsafe_op_in_unsafe_fn)]
#[path="../../src/c2rust.rs"] mod c2rust;
#[path="../../src/py2rust.rs"] mod py2rust;
#[path="../../src/basic2rust.rs"] mod basic2rust;
#[path="../../src/i18n.rs"] mod i18n;
#[path="../../src/mini.rs"] mod mini;
#[path="../../src/emit_py.rs"] mod emit_py;
use std::cell::RefCell;
thread_local! { static DATA: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }

// The JS worker owns one instance. Pointers expire on the next resizing call.
#[no_mangle]
pub extern "C" fn reserve_source(len: usize) -> *mut u8 {
    DATA.with_borrow_mut(|b| { b.resize(len,0); b.as_mut_ptr() })
}
#[no_mangle]
pub extern "C" fn result_ptr() -> *const u8 {
    DATA.with_borrow(|b| b.as_ptr())
}
#[no_mangle]
pub extern "C" fn convert(mode:u32) -> usize {
    DATA.with_borrow_mut(|b| {
        let (name,src)=std::str::from_utf8(b).unwrap().split_once('\n').unwrap();
        let mut notes=Vec::new();
        let files=match mode {
            0=>c2rust::convert(src,name,&mut notes),
            1=>py2rust::convert(src,name,&mut notes),
            2=>emit_py::c2py(src,name,&mut notes),
            3=>emit_py::rust2py(src,name,&mut notes),
            4=>basic2rust::convert_dialect(src,name,&mut notes,"default"),
            _=>return 0,
        };
        *b=serde_json::to_vec(&(files,notes)).unwrap();
        b.len()
    })
}
