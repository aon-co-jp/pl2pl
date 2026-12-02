program f31
  implicit none
  integer :: a(5)
  real :: b(4)
  integer :: i, s
  data a /3*0, 7, 8/
  data b /2*1.5, 2.5, 3.5/
  s = 0
  do i = 1, 5
    s = s + a(i)
  end do
  print *, s
  print *, b(1), b(2), b(4)
end program f31
