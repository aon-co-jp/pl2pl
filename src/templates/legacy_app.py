"""build.sh でビルドした元のプログラムを呼ぶ橋渡し。時間と出力の量に上限を付ける。"""
import os
import subprocess
import sys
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
            done = subprocess.run([os.path.join(BASE, path)], stdin=subprocess.DEVNULL, stdout=out, timeout=TIMEOUT)
        except subprocess.TimeoutExpired:
            return {"code": "deadline_exceeded"}
        except OSError as error:
            print(f"{path}: {error} (build.sh を先に実行してください)", file=sys.stderr)
            return {"code": "internal"}
        out.seek(0)
        text = out.read(MAX_OUTPUT).decode("utf-8", errors="replace")
    # シグナルで落ちた(戻り値が負)ときは成功にしない
    if done.returncode < 0:
        print(f"{path}: the program crashed (signal {-done.returncode})", file=sys.stderr)
        return {"code": "internal"}
    # 起動用の sh が、呼ぶ先(php など)を実行できなかった
    if done.returncode in (126, 127) and not text:
        return {"code": "internal"}
    return {"output": text, "exit": done.returncode}


# build.sh が作る実行ファイルの登録表
