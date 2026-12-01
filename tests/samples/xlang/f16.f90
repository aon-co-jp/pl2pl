program f16
  logical :: ok, ng
  integer :: i
  i = 4
  ok = i > 3
  ng = .not. ok .or. i == 0
  print *, ok, ng
  if (ok .and. .not. ng) then
    print *, i
  end if
end program f16
