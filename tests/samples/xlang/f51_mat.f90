program f51
  implicit none
  integer :: m(2,2)
  m = reshape((/ 1, 2, 3, 4 /), (/ 2, 2 /))
  print *, m(1,1), m(2,1), m(1,2), m(2,2)
  print *, sum(m), maxval(m)
end program f51
