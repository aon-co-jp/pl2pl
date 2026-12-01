program f18
  implicit none
  integer :: n, k, a(5), i
  real :: x, y
  n = 6
  k = fact(n)
  print *, k
  x = 2.5
  y = half(x)
  print *, y
  call swap2(n, k)
  print *, n, k
  do i = 1, 5
    a(i) = i * i
  end do
  call total(a, 5, k)
  print *, k
  call bump(x)
  print *, x
  print *, sq(3) + sq(4)
contains
  integer function fact(m)
    integer, intent(in) :: m
    integer :: j
    fact = 1
    do j = 2, m
      fact = fact * j
    end do
  end function fact
  real function half(v)
    real, intent(in) :: v
    half = v / 2.0
  end function half
  integer function sq(m)
    integer :: m
    sq = m * m
  end function sq
  subroutine swap2(p, q)
    integer, intent(inout) :: p, q
    integer :: t
    t = p
    p = q
    q = t
  end subroutine swap2
  subroutine total(arr, cnt, s)
    integer, intent(in) :: cnt
    integer, intent(in) :: arr(cnt)
    integer, intent(out) :: s
    integer :: i
    s = 0
    do i = 1, cnt
      s = s + arr(i)
    end do
  end subroutine total
  subroutine bump(z)
    real, intent(inout) :: z
    z = z + 1.5
  end subroutine bump
end program f18
