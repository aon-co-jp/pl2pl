program f14
  integer :: i, n
  i = 0
  n = 1
  do while (n < 100)
    n = n * 3
    i = i + 1
  end do
  if (n > 200) then
    print *, 1
  else if (n > 50) then
    print *, 2
  else
    print *, 3
  end if
  print *, i, n
end program f14
