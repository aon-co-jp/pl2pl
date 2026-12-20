set -euo pipefail
for a in c cpp cobol fortran pascal perl php; do
 PYTHONPATH=pydeps python3 -c "from ${a}_fastapi import app; import sys; sys.stdout.write(''.join(app.state.calculate()))" > "${a}_fastapi.actual"
 for t in spring spring_boot; do
 d=${a}_$t
 javac -encoding UTF-8 -cp "$(cat cp.txt)" -d "$d" "$d/Calculation.java"
 java -cp "$d:$(cat cp.txt)" migration.Entry > "$d.actual"
 done
done
