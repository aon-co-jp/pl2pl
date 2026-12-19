import json
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from threading import Thread
from advice import explain


class Contract(unittest.TestCase):
    def test_connect(self):
        seen = []

        class Stub(BaseHTTPRequestHandler):
            def log_message(self, *args):
                pass

            def do_POST(self):
                seen.append((self.path, self.headers.get("Connect-Protocol-Version"),
                             json.loads(self.rfile.read(int(self.headers["Content-Length"])))))
                self.send_response(200 if len(seen) == 1 else 503)
                self.end_headers()
                self.wfile.write(json.dumps({"text": "要確認", "engine": "stub"}).encode())

        candidates = [dict(name="example", version="1", evidence="未検証", secret="EXCLUDED")]
        with HTTPServer(("127.0.0.1", 0), Stub) as server:
            worker = Thread(target=server.serve_forever, daemon=True)
            worker.start()
            try:
                self.assertEqual(explain(candidates, port=server.server_port), "要確認")
                with self.assertRaises(RuntimeError):
                    explain(candidates, port=server.server_port)
            finally:
                server.shutdown()
                worker.join()
        self.assertEqual(len(seen), 2)
        path, protocol, request = seen[0]
        self.assertEqual((path, protocol), ("/aruaru_llm.Llm/GenerateQwen", "1"))
        self.assertNotIn("EXCLUDED", request["prompt"])
        self.assertIn("未検証", request["prompt"])


if __name__ == "__main__":
    unittest.main()
