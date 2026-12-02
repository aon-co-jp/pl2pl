program p
  implicit none
  integer :: a(5), b(5), c(5), i
  do i = 1, 5
    a(i) = i
  end do
  b = 0
  c = 0
  where (a > 2)
    b = a * 10
    c = a + 1
  elsewhere
    b = -1
  end where
  do i = 1, 5
    print *, b(i), c(i)
  end do
end program p
