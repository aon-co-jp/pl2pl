# HTTP の受け口(Python の標準ライブラリだけ)。ルートの判定と処理は server.mojo に書く。
# HTTP intake using only the Python standard library. Routing and handlers live in server.mojo.
import http.client
import json
import socket

LIMIT = 65536


class Host:
    def __init__(self, port=8080):
        self.server = socket.create_server(("127.0.0.1", port))
        self.conn = None

    def next(self):
        """次の要求を (メソッド, パス) で返す。受け付けられない要求はここで断る。"""
        while True:
            self.conn, _ = self.server.accept()
            try:
                self.conn.settimeout(5)
                stream = self.conn.makefile("rb")
                line = stream.readline(8193)
                parts = line.decode("latin-1").split()
                if len(line) > 8192 or len(parts) != 3 or not parts[2].startswith("HTTP/1."):
                    self.reply(400, "bad request")
                    continue
                headers = http.client.parse_headers(stream)
                if headers.get("transfer-encoding"):
                    self.reply(411, "length required")
                    continue
                length = headers.get("content-length", "0")
                if not (length.isascii() and length.isdigit()):
                    self.reply(400, "bad request")
                    continue
                if int(length) > LIMIT:
                    self.reply(413, "too large")
                    continue
                stream.read(int(length))
                return (parts[0], parts[1].split("?")[0])
            except Exception:
                self.close()

    def reply(self, status, message):
        key = "todo" if status == 501 else "error"
        body = json.dumps({key: message}).encode()
        head = (
            f"HTTP/1.1 {status} {http.client.responses.get(status, '')}\r\n"
            "content-type: application/json\r\nx-content-type-options: nosniff\r\n"
            f"content-length: {len(body)}\r\nconnection: close\r\n\r\n"
        )
        try:
            self.conn.sendall(head.encode() + body)
            self.conn.shutdown(socket.SHUT_WR)
            # 読み残した本文を捨ててから閉じる(途中で切ると応答が届かないことがある)
            for _ in range(64):
                if not self.conn.recv(65536):
                    break
        except OSError:
            pass
        self.close()

    def close(self):
        if self.conn:
            self.conn.close()
            self.conn = None
