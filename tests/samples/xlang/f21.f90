program f21
  integer :: i, k
  do i = 1, 7
    select case (i)
    case (1)
      k = 10
    case (2, 3)
      k = 20
    case (4:5)
      k = 30
    case default
      k = 99
    end select
    print *, i, k
  end do
end program f21
