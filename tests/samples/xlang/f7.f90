program f7
  implicit none
  integer :: i = 3, k = 7
  real :: x
  double precision :: y
  x = i
  x = x / 2 + k
  y = k * 0.5d0 + i
  print *, x
  print *, y
  if (x > i) then
    print *, k
  end if
end program f7
