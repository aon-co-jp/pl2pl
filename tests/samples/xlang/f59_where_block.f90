program wb
  integer :: a(5)
  a = (/ -2, 3, -1, 0, 5 /)
  where (a < 0)
    a = 0
  elsewhere
    a = 1
  end where
  print *, a
end program wb
