program t38
  implicit none
  integer :: k
  integer :: a, b
  k = fact(5)
  print *, k
  call swap2(3, 8, a, b)
  print *, a, b
  print *, max(a, b), min(a, b), abs(a - b)
contains
  recursive function fact(n) result(r)
    integer, intent(in) :: n
    integer :: r
    if (n <= 1) then
      r = 1
    else
      r = n * fact(n - 1)
    end if
  end function fact
  subroutine swap2(x, y, p, q)
    integer, intent(in) :: x, y
    integer, intent(out) :: p, q
    p = y
    q = x
  end subroutine swap2
end program t38