program f36
  implicit none
  integer :: i, n
  integer :: c(3) = (/ 1, 2, 3 /)
  real :: s
  n = 3
  s = 0.0
  do i = 1, n
    select case (c(i))
    case (1)
      s = s + 1.5
    case (2, 3)
      s = s + 10.0
    case default
      s = s - 1.0
    end select
  end do
  print *, s
  print *, sum(c), maxval(c)
end program f36