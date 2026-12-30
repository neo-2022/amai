#!/usr/bin/env bash
set -Eeuo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
python3 - "$ROOT/scripts" <<'PY'
import sys
sys.path.insert(0, sys.argv[1])
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import threading
from qdrant_http_probe import request_status

class ResetThenReady(BaseHTTPRequestHandler):
    attempts = 0
    def do_GET(self):
        type(self).attempts += 1
        if type(self).attempts <= 3:
            self.connection.shutdown(2)
            self.connection.close()
            return
        self.send_response(200)
        self.end_headers()
        self.wfile.write(b"ready")
    def log_message(self, *_):
        pass

server = ThreadingHTTPServer(("127.0.0.1", 0), ResetThenReady)
thread = threading.Thread(target=server.serve_forever, daemon=True)
thread.start()
try:
    status = request_status(
        f"http://127.0.0.1:{server.server_port}/collections",
        timeout_seconds=1,
        retry_seconds=4,
        retry_interval_seconds=0.05,
    )
    assert status == 200, status
    assert ResetThenReady.attempts == 4, ResetThenReady.attempts
finally:
    server.shutdown()
    server.server_close()
    thread.join(timeout=2)

class Unauthorized(BaseHTTPRequestHandler):
    attempts = 0
    def do_GET(self):
        type(self).attempts += 1
        self.send_response(401)
        self.end_headers()
    def log_message(self, *_):
        pass

server = ThreadingHTTPServer(("127.0.0.1", 0), Unauthorized)
thread = threading.Thread(target=server.serve_forever, daemon=True)
thread.start()
try:
    status = request_status(
        f"http://127.0.0.1:{server.server_port}/collections",
        timeout_seconds=1,
        retry_seconds=4,
        retry_interval_seconds=0.05,
    )
    assert status == 401, status
    assert Unauthorized.attempts == 1, Unauthorized.attempts
finally:
    server.shutdown()
    server.server_close()
    thread.join(timeout=2)

class UnavailableThenReady(BaseHTTPRequestHandler):
    attempts = 0
    def do_GET(self):
        type(self).attempts += 1
        self.send_response(503 if type(self).attempts <= 2 else 200)
        self.end_headers()
    def log_message(self, *_):
        pass

server = ThreadingHTTPServer(("127.0.0.1", 0), UnavailableThenReady)
thread = threading.Thread(target=server.serve_forever, daemon=True)
thread.start()
try:
    status = request_status(
        f"http://127.0.0.1:{server.server_port}/collections",
        timeout_seconds=1,
        retry_seconds=4,
        retry_interval_seconds=0.05,
    )
    assert status == 200, status
    assert UnavailableThenReady.attempts == 3, UnavailableThenReady.attempts
finally:
    server.shutdown()
    server.server_close()
    thread.join(timeout=2)

print("PASS: Qdrant HTTP probe retries connection resets and transient 503 responses")
print("PASS: Qdrant HTTP probe returns authentication failures immediately without retry")
PY
echo "proof_qdrant_http_probe: PASS"
