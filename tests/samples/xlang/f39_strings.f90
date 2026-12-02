program t39
  implicit none
  character(len=20) :: s, t
  logical :: ok
  integer :: n
  s = "hello"
  t = trim(s) // " world"
  n = len_trim(t)
  ok = n > 5 .and. .not. (n > 100)
  print *, trim(t)
  print *, n
  print *, ok
end program t39