program f54
  implicit none
  integer :: v(4) = (/ 5, 6, 7, 8 /)
  integer :: m(2,2)
  m = reshape((/ 1, 2, 3, 4 /), (/ 2, 2 /))
  print *, sum(v), v(3)
  print *, m(2,1), m(1,2)
end program f54
