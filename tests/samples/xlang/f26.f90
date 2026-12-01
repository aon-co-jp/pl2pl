program f26
  character(len=3) :: g(2,2)
  integer :: i, j
  do i = 1, 2
    do j = 1, 2
      g(i,j) = 'ab'
    end do
  end do
  g(2,1) = 'xyz'
  print *, g(1,1), g(2,1)
end program f26
