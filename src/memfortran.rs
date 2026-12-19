//! Bounded, reversible Fortran memory statements. Reuse memport validation
//! before emitting either native array operations or integer-only C ABI calls.
use super::{parse, RMOJO};

const DIRECT: [&str; 8] = [
    "allocate($d(0:$n-1),source=0_int8)",
    "$d($i:$i+$n-1) = octet($v_int64)",
    "$d($i:$i+$n-1) = $s($j:$j+$n-1)",
    "call move_bytes($d,$i,$j,$n)",
    "print '(i0)', compare_bytes($d($i:$i+$n-1),$s($j:$j+$n-1))",
    "print '(i0)', unsigned_byte($d($i))",
    "call put_le($d,$i,$v_int64)",
    "print '(i0)', get_le($d,$i)",
];
const ABI: [&str; 8] = [
    "$d = checked(rmem_alloc($n_k))",
    "rc = checked(rmem_memset($d,$i_k,$v_k,$n_k))",
    "rc = checked(rmem_memcpy($d,$i_k,$s,$j_k,$n_k))",
    "rc = checked(rmem_memmove($d,$i_k,$d,$j_k,$n_k))",
    "rc = checked(rmem_memcmp($d,$i_k,$s,$j_k,$n_k),.true.); print '(i0)', rc",
    "rc = checked(rmem_get($d,$i_k)); print '(i0)', rc",
    "rc = checked(rmem_write_u32_le($d,$i_k,$v_k))",
    "rc = checked(rmem_read_u32_le($d,$i_k)); print '(i0)', rc",
];

const NATIVE_HELPERS: &str = r#"contains
  elemental integer(int8) function octet(v)
    integer(int64), intent(in) :: v
    octet = int(modulo(v+128_int64,256_int64)-128_int64,int8)
  end function
  elemental integer(int64) function unsigned_byte(v)
    integer(int8), intent(in) :: v
    unsigned_byte = iand(int(v,int64),255_int64)
  end function
  subroutine move_bytes(buf,i,j,n)
    integer(int8), intent(inout) :: buf(0:)
    integer, intent(in) :: i,j,n
    buf(i:i+n-1) = buf(j:j+n-1)
  end subroutine
  integer function compare_bytes(x,y)
    integer(int8), intent(in) :: x(:),y(:)
    integer :: i
    compare_bytes = 0
    do i=1,size(x)
      if (x(i)==y(i)) cycle
      compare_bytes = merge(-1,1,unsigned_byte(x(i))<unsigned_byte(y(i)))
      return
    end do
  end function
  subroutine put_le(buf,i,v)
    integer(int8), intent(inout) :: buf(0:)
    integer, intent(in) :: i
    integer(int64), intent(in) :: v
    integer :: j
    do j=0,3
      buf(i+j) = octet(shiftr(v,8*j))
    end do
  end subroutine
  integer(int64) function get_le(buf,i)
    integer(int8), intent(in) :: buf(0:)
    integer, intent(in) :: i
    integer :: j
    get_le = 0
    do j=0,3
      get_le = ior(get_le,shiftl(unsigned_byte(buf(i+j)),8*j))
    end do
  end function
"#;

fn header(abi: bool) -> String {
    if !abi {
        return "program memory\n  use iso_fortran_env, only: int8,int64\n  implicit none\n  integer(int8), allocatable :: a(:), b(:)\n".into();
    }
    let mut s=String::from("program memory\n  use iso_c_binding, only: k => c_int64_t\n  implicit none\n  integer(k) :: a=0, b=0, rc\n  interface\n");
    for (op, count) in [
        ("alloc", 1),
        ("free", 1),
        ("memset", 4),
        ("memcpy", 5),
        ("memmove", 5),
        ("memcmp", 5),
        ("get", 2),
        ("write_u32_le", 3),
        ("read_u32_le", 2),
    ] {
        let args = (1..=count)
            .map(|n| format!("x{n}"))
            .collect::<Vec<_>>()
            .join(",");
        s+=&format!("    function rmem_{op}({args}) bind(c,name=\"rmem_{op}\") result(v)\n      import :: k\n      integer(k), value :: {args}\n      integer(k) :: v\n    end function\n");
    }
    s + "  end interface\n"
}

const ABI_HELPERS: &str = r#"  call release_buffers()
contains
  subroutine release_buffers()
    integer(k) :: x,y
    x=0; y=0
    if(a>0) x=rmem_free(a)
    if(b>0) y=rmem_free(b)
    if(x<0 .or. y<0) error stop "rmem_free failed"
  end subroutine
  integer(k) function checked(v,comparison)
    integer(k), intent(in) :: v
    logical, optional, intent(in) :: comparison
    if (v<0 .and. .not.(present(comparison) .and. v==-1)) then
      call release_buffers()
      error stop "invalid memory operation"
    end if
    checked=v
  end function
"#;

fn translate(body: &str, from: &[&str; 8], to: &[&str; 8]) -> Result<String, String> {
    let mut result = String::new();
    for (idx, line) in body.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('!') {
            continue;
        }
        let (op, args) = from
            .iter()
            .enumerate()
            .find_map(|(op, pattern)| parse(pattern, line).map(|v| (op, v)))
            .ok_or_else(|| format!("Unsupported buffer statement on line {}", idx + 1))?;
        let mut text = to[op].to_string();
        for (k, v) in args {
            text = text.replace(&format!("\x24{k}"), &v);
        }
        result += &text;
        result.push('\n');
    }
    Ok(result)
}
pub(super) fn emit(src: &str, abi: bool) -> Result<String, String> {
    let ops = if abi { &ABI } else { &DIRECT };
    let body = translate(
        src.strip_prefix("import rmem\n")
            .ok_or("Missing rmem import")?,
        &RMOJO,
        ops,
    )?;
    Ok(format!(
        "{}! PL2PL-MEM-BODY\n{}! PL2PL-MEM-END\n{}end program memory\n",
        header(abi),
        body,
        if abi { ABI_HELPERS } else { NATIVE_HELPERS }
    ))
}
pub(super) fn decode(src: &str, abi: bool) -> Result<String, String> {
    let normalized = src.replace("\r\n", "\n");
    let text = normalized.trim();
    let body = if text.contains("! PL2PL-MEM-BODY") {
        text.strip_prefix(&(header(abi) + "! PL2PL-MEM-BODY\n"))
            .and_then(|s| {
                s.strip_suffix(&format!(
                    "! PL2PL-MEM-END\n{}end program memory",
                    if abi { ABI_HELPERS } else { NATIVE_HELPERS }
                ))
            })
            .ok_or("Edited or incompatible Fortran wrapper")?
    } else {
        text
    };
    let result = translate(
        &body.to_ascii_lowercase(),
        if abi { &ABI } else { &DIRECT },
        &RMOJO,
    )?;
    Ok("import rmem\n".to_string() + &result)
}
