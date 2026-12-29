"""pl2pl が生成した Web 入口。起動: uvicorn main:web(待ち受けは既定で 127.0.0.1)。

呼び出し: POST /cobol_to.Program/Run  {"program": "名前"}(Connect の JSON 形式)
"""
import asyncio
import json
import os

from fastapi import FastAPI, Request
from fastapi.responses import JSONResponse
from fastapi.staticfiles import StaticFiles

from app import run_program

MAX_BODY = 64 * 1024
TIMEOUT = 30
STATUS = {"invalid_argument": 400, "not_found": 404, "resource_exhausted": 413, "internal": 500, "deadline_exceeded": 504}

web = FastAPI(docs_url=None, redoc_url=None, openapi_url=None)


def reply(result: dict) -> JSONResponse:
    return JSONResponse(result, status_code=STATUS.get(result.get("code"), 200))


async def read_limited(request: Request) -> bytes | None:
    """本文を読む。上限を超えたら None(分割送信でも数える)。"""
    body = bytearray()
    async for chunk in request.stream():
        body += chunk
        if len(body) > MAX_BODY:
            return None
    return bytes(body)


@web.middleware("http")
async def security_headers(request: Request, call_next):
    response = await call_next(request)
    response.headers["x-content-type-options"] = "nosniff"
    return response


@web.post("/cobol_to.Program/Run")
async def run(request: Request) -> JSONResponse:
    body = await read_limited(request)
    if body is None:
        return reply({"code": "resource_exhausted"})
    try:
        data = json.loads(body)
    except ValueError:
        return reply({"code": "invalid_argument"})
    if not isinstance(data, dict) or not isinstance(data.get("program"), str):
        return reply({"code": "invalid_argument"})
    # 同期処理は別スレッドで動かし、時間切れなら待つのをやめて 504 を返す
    job = asyncio.get_running_loop().run_in_executor(None, run_program, data)
    try:
        return reply(await asyncio.wait_for(job, TIMEOUT + 1))
    except TimeoutError:
        return reply({"code": "deadline_exceeded"})


# 画面なし(--frontend none)では web/ が無いので配らない(GET は 404)
if os.path.isdir(os.path.join(os.path.dirname(os.path.abspath(__file__)), "web")):
    web.mount("/", StaticFiles(directory=__import__("pathlib").Path(__file__).resolve().parent / "web", html=True), name="web")
