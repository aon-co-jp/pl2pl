program f55
  implicit none
  integer :: a(2,2,2)
  a = reshape((/ 1, 2, 3, 4, 5, 6, 7, 8 /), (/ 2, 2, 2 /))
  print *, a(1,1,1), a(2,1,1), a(1,2,1), a(1,1,2), a(2,2,2)
  print *, sum(a)
end program f55
