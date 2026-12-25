fn main() {
    let mut a = vec![0u8; 8];
    let mut b = vec![0u8; 8];
    unsafe { std::ptr::write_bytes(a.as_mut_ptr().add(0), 65, 8); }
    unsafe { std::ptr::copy_nonoverlapping(a.as_ptr().add(0), b.as_mut_ptr().add(0), 8); }
    unsafe { std::ptr::copy(b.as_ptr().add(0), b.as_mut_ptr().add(1), 7); }
    println!("{}", b[1]);
    println!("{}", a[0..0+8].cmp(&b[0..0+8]) as i8);
}
