program t46
  implicit none
  integer :: a(5), i, k
  a = (/ 4, 9, 2, 7, 5 /)
  k = maxval(a)
  print *, k, minval(a), sum(a)
  print *, maxloc(a, 1)
  print *, merge(1, 2, k > 5)
  print *, mod(17, 5), abs(-3)
  select case (k)
  case (9)
    print *, 'nine'
  case default
    print *, 'other'
  end select
  i = 0
  do while (i < 3)
    i = i + 1
  end do
  print *, i
end program t46
