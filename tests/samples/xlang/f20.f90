program f20
  implicit none
  integer :: i, k
  real :: x
  double precision :: d
  logical :: ok
  k = 42
  x = 3.14159
  d = 2.5d0
  ok = .true.
  print '(I5)', k
  print '(I6.4,2X,F8.3)', k, x
  write(*, '(A,I3)') 'value=', k
  write(*,'(F10.2,1X,E12.4)') x, d
  print '(L3)', ok
  do i = 1, 3
    write(*, '(I2,A,F6.1)') i, ' -> ', x * i
  end do
  print '(3I4)', 1, 2, 3, 4, 5, 6, 7
  print 100, k, x
100 format('k=', I4, ' x=', F7.2)
  write(*,*) 'done', k
end program f20
