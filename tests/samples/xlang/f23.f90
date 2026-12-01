program f23
  character(len=5) :: s
  integer :: i, k
  do i = 1, 3
    if (i == 1) s = 'red'
    if (i == 2) s = 'green'
    if (i == 3) s = 'blue'
    select case (s)
    case ('red')
      k = 1
    case ('green', 'blue')
      k = 2
    case default
      k = 0
    end select
    print *, i, k
  end do
end program f23
