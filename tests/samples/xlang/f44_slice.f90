program t44
  implicit none
  integer :: a(5)
  integer :: i
  do i = 1, 5
    a(i) = i * 2
  end do
  print *, sum(a(2:4))
  print *, any(a > 8), all(a > 0)
  print *, count(a > 4)
end program t44