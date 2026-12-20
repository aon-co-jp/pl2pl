#!/bin/bash
set -euo pipefail
printf '42\n-8\n' > expected
gcc seed.c -o calc_c
g++ seed.cpp -o calc_cpp
gfortran seed.f90 -o calc_fortran
cobc -free -x seed.cob -o calc_cobol
if command -v fpc >/dev/null; then
 fpc -ocalc_pascal seed.pas
else
 for f in fp-*.deb; do dpkg-deb -x "$f" local; done
 base=local/usr/lib/x86_64-linux-gnu/fpc/3.2.2
 "$base/ppcx64" -Fu"$base/units/x86_64-linux/rtl" -ocalc_pascal seed.pas
fi
php seed.php > php.out
perl seed.pl > perl.out
for a in cobol c cpp fortran pascal php perl; do
 if [[ $a != php && $a != perl ]]; then ./calc_$a > "$a.out"; fi
 diff expected "$a.out"
 echo "$a source OK"
 PYTHONPATH=pydeps python3 -c "from fast_$a import app; print(*app.state.calculate(),sep='\\n')" > "$a.fastapi"
 diff "$a.out" "$a.fastapi"
 echo "$a fastapi OK"
 for t in spring spring-boot; do
 d=$a-$t
 javac -cp "$(cat cp.txt)" -d "$d" "$d/Calculation.java"
 java -cp "$d:$(cat cp.txt)" migration.Entry > "$d.out"
 diff "$a.out" "$d.out"
 echo "$a $t OK"
 done
done