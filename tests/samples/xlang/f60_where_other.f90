program wo
  integer :: a(5), b(5)
  a = (/ -2, 3, -1, 0, 5 /)
  b = (/ 7, 7, 7, 7, 7 /)
  where (a < 0) b = 0
  print *, b
  where (a > 0)
    b = 9
  elsewhere
    b = 4
  end where
  print *, b
end program wo
