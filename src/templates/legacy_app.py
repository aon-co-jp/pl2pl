"""build.sh でビルドした元のプログラムを呼ぶ橋渡し。時間と出力の量に上限を付ける。"""
import os
import subprocess
import tempfile

BASE = os.path.dirname(os.path.abspath(__file__))
TIMEOUT = 30
MAX_OUTPUT = 1024 * 1024


def run_program(body: dict) -> dict:
    path = PROGRAMS.get(body.get("program"))
    if path is None:
        return {"code": "not_found"}
    # 出力はメモリではなく一時ファイルに受け、先頭の MAX_OUTPUT だけを読む
    with tempfile.TemporaryFile() as out:
        try:
            done = subprocess.run([os.path.join(BASE, path)], stdout=out, timeout=TIMEOUT)
        except subprocess.TimeoutExpired:
            return {"code": "deadline_exceeded"}
        out.seek(0)
        text = out.read(MAX_OUTPUT).decode("utf-8", errors="replace")
    return {"output": text, "exit": done.returncode}


# build.sh が作る実行ファイルの登録表
