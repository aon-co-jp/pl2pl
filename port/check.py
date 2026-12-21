import json
import subprocess
import sys
from urllib.request import urlopen

from fastapi import FastAPI
from fastapi.testclient import TestClient
from graphql import build_schema, graphql_sync

app = FastAPI(openapi_url=None, docs_url=None, redoc_url=None)
schema = build_schema("type Query { convertedPage: String! }")
operation = "query { convertedPage }"


def convert(info):
    result = subprocess.run(
        [sys.argv[1]], input=json.dumps(info.context).encode(),
        capture_output=True, timeout=10, check=True,
    )
    return result.stdout.decode()


@app.post("/graphql")
def dispatch(body: dict):
    if set(body) != {"id", "input"} or body["id"] != "page.convert":
        return {"errors": [{"message": "Unknown operation"}]}
    result = graphql_sync(schema, operation, root_value={"convertedPage": convert},
                          context_value=body["input"])
    if result.errors:
        return {"errors": [{"message": "Conversion failed"}]}
    return {"data": result.data}


if __name__ == "__main__":
    data = {"source": "<p>東京</p>", "target": "vue"}
    request = {"id": "page.convert", "input": data}
    with TestClient(app) as client:
        def post(payload):
            response = client.post("/graphql", json=payload)
            response.raise_for_status()
            return response.json()
        assert post(request) == {"data": {"convertedPage": "<template><p>東京</p></template>\n"}}
        assert "errors" in post(dict(request, query=operation))
        assert "errors" in post(dict(request, id="unknown"))
        assert "errors" in post(dict(request, input=dict(data, source="<p>{x}</p>")))
    with subprocess.Popen([sys.argv[1], "--preview"], stdin=subprocess.PIPE,
                          stderr=subprocess.PIPE) as proc:
        try:
            proc.stdin.write(json.dumps(data).encode())
            proc.stdin.close()
            url = proc.stderr.readline().decode().strip()
            assert url.startswith("http://127.0.0.1:"), url
            with urlopen(url, timeout=5) as response:
                html = response.read().decode()
            assert "&lt;p&gt;東京&lt;/p&gt;" in html, html[:400]
            assert proc.wait(timeout=6) == 0
        finally:
            if proc.poll() is None:
                proc.kill()
    print("FastAPI GraphQL and RFaRea preview passed")
