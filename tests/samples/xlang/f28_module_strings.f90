module nm
  implicit none
  character(len=8) :: label = 'init'
  character(len=4) :: tag
contains
  subroutine setl()
    label = 'changed'
    tag = 'ab'
  end subroutine setl
end module nm

program f28
  use nm
  implicit none
  print *, label
  call setl()
  print *, label
  print *, tag
  print *, len(label)
end program f28
