#!/bin/sh
# 編集後の確認: 同じ処理を Python と RMojo で動かし、結果が一致するかを調べる
cd "$(dirname "$0")" || exit 2
RMOJO=${RMOJO:-rmojo}
t=$(mktemp -d)
cat logic.py cases.py > "$t/run.py"
python3 "$t/run.py" > "$t/py.txt" 2>&1 || { echo "NG: Python 版が失敗しました"; cat "$t/py.txt"; exit 1; }
if "$RMOJO" run "$t/run.py" > "$t/rm.txt" 2>&1 && cmp -s "$t/py.txt" "$t/rm.txt"; then
  echo "OK: Python と RMojo の結果が一致しました"
else
  echo "NG: 一致しません。公開は Python 版のままにしてください"; diff "$t/py.txt" "$t/rm.txt" | head -20; exit 1
fi
