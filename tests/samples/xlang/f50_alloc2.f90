program f50
  implicit none
  integer, allocatable :: v(:)
  integer :: i, s
  if (.not. allocated(v)) print *, 'none'
  allocate(v(4))
  do i = 1, size(v)
    v(i) = i * 3
  end do
  s = sum(v)
  print *, s, size(v)
  if (allocated(v)) print *, 'yes'
  deallocate(v)
  if (.not. allocated(v)) print *, 'gone'
end program f50
