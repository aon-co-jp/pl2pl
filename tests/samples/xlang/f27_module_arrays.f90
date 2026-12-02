module tbl
  implicit none
  integer, parameter :: n = 5
  integer :: a(5)
  real :: w(3) = 0.0
  integer :: g(2,3)
contains
  subroutine fill()
    integer :: i, j
    do i = 1, 5
      a(i) = i * i
    end do
    do i = 1, 3
      w(i) = i * 0.5
    end do
    do i = 1, 2
      do j = 1, 3
        g(i,j) = i * 10 + j
      end do
    end do
  end subroutine fill
  subroutine bump(k)
    integer :: k
    a(k) = a(k) + 100
  end subroutine bump
end module tbl

program f27
  use tbl
  implicit none
  integer :: i, s
  call fill()
  call bump(2)
  s = 0
  do i = 1, 5
    s = s + a(i)
  end do
  print *, s
  print *, a(2), a(5)
  print *, w(3)
  print *, g(2,3)
end program f27
