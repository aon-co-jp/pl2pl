program f19
  implicit none
  character(len=10) :: a, b
  character(len=20) :: c
  integer :: n
  a = 'hello'
  b = 'world'
  c = trim(a) // ' ' // trim(b)
  print *, c
  print *, 'len=', len(c), len_trim(c)
  if (a == 'hello') then
    print *, 'same'
  end if
  if (a /= b) print *, 'diff'
  print *, a(1:3)
  n = len_trim(a)
  print *, n
  print *, 'x' // 'y'
end program f19
