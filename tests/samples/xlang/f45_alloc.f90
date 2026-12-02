program t45
  implicit none
  integer, allocatable :: v(:)
  integer :: i
  if (.not. allocated(v)) print *, 'none'
  allocate(v(3))
  do i = 1, 3
    v(i) = i * 2
  end do
  if (allocated(v)) print *, size(v), v(3)
  deallocate(v)
  if (.not. allocated(v)) print *, 'freed'
end program t45
