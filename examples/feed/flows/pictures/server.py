#!/usr/bin/env python3
"""The pictures flows' server (examples/feed/flows/pictures.yaml): HTTPS with a test CA of the
flows' own, so the phone reaches it as it would the web (Image(url:) loads https: only).

  /ready.png        a picture, at once (green, 1024 px: the phone decodes it at the size shown)
  /slow.png         a picture after --slow seconds (5; purple)
  /missing.png      404
  /list/<n>.png     picture n, its own color (512 px)
  /slow/…           any of these after --list-delay-ms (4 s: a list whose rows leave first)

Every request is a line in the log: `<ms> <path> <status> served|aborted`, `aborted` when the
phone closed the connection before the answer was written (its row left: the load was
cancelled). `run` counts them.

  server.py --port 8443 --cert leaf.pem --key leaf.key --log requests.log
"""

import argparse
import ssl
import struct
import sys
import threading
import time
import zlib
import select
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

SLOW = 5.0
LIST_DELAY = 4.0


def png(width, height, rgb):
    """A solid PNG, written by hand (no PIL on every machine)."""
    row = b"\x00" + bytes(rgb) * width
    raw = zlib.compress(row * height, 9)

    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)

    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) + chunk(b"IDAT", raw) + chunk(b"IEND", b"")


def hue(n):
    """Picture n's color: around the wheel, never grey."""
    h = (n * 37) % 360 / 60.0
    x = int(255 * (1 - abs(h % 2 - 1)))
    return [(255, x, 0), (x, 255, 0), (0, 255, x), (0, x, 255), (x, 0, 255), (255, 0, x)][int(h) % 6]


READY = png(1024, 1024, (40, 170, 70))
SLOW_PNG = png(1024, 1024, (130, 60, 200))
LIST = {}
lock = threading.Lock()
log_file = None
started = time.monotonic()


def log(path, status, outcome):
    line = f"{int((time.monotonic() - started) * 1000)} {path} {status} {outcome}\n"
    with lock:
        log_file.write(line)
        log_file.flush()
    sys.stdout.write(line)
    sys.stdout.flush()


class Handler(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *args):
        pass

    def gone(self):
        """The phone closed the connection (a TLS socket reads b'' or fails once it's closed)."""
        sock = self.connection
        readable, _, _ = select.select([sock], [], [], 0)
        if not readable:
            return False
        try:
            sock.setblocking(False)
            return sock.recv(1) == b""
        except ssl.SSLWantReadError:
            return False
        except (ssl.SSLError, OSError):
            return True
        finally:
            try:
                sock.setblocking(True)
            except OSError:
                pass

    def wait(self, seconds):
        """Sleeps, unless the phone goes away first: False if it did."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if self.gone():
                return False
            time.sleep(0.05)
        return True

    def do_GET(self):
        path = self.path.split("?")[0]
        delay = 0.0
        if path.startswith("/slow/"):
            path, delay = path[len("/slow"):], LIST_DELAY
        if path == "/ready.png":
            status, body = 200, READY
        elif path == "/slow.png":
            status, body, delay = 200, SLOW_PNG, max(delay, SLOW)
        elif path.startswith("/list/") and path.endswith(".png") and path[6:-4].isdigit():
            n = int(path[6:-4])
            if n not in LIST:
                LIST[n] = png(512, 512, hue(n))
            status, body = 200, LIST[n]
        else:
            status, body = 404, b"not here\n"
        if delay and not self.wait(delay):
            log(self.path, status, "aborted")
            self.close_connection = True
            return
        try:
            self.send_response(status)
            self.send_header("Content-Type", "image/png" if status == 200 else "text/plain")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)
            self.wfile.flush()
            log(self.path, status, "served")
        except (BrokenPipeError, ConnectionResetError, ssl.SSLError):
            log(self.path, status, "aborted")
            self.close_connection = True


def main():
    global log_file, SLOW, LIST_DELAY
    parser = argparse.ArgumentParser()
    parser.add_argument("--port", type=int, default=8443)
    parser.add_argument("--bind", default="0.0.0.0")
    parser.add_argument("--cert", required=True)
    parser.add_argument("--key", required=True)
    parser.add_argument("--log", required=True)
    parser.add_argument("--slow", type=float, default=SLOW)
    parser.add_argument("--list-delay-ms", type=int, default=int(LIST_DELAY * 1000))
    args = parser.parse_args()
    SLOW, LIST_DELAY = args.slow, args.list_delay_ms / 1000
    log_file = open(args.log, "a")
    context = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    context.minimum_version = ssl.TLSVersion.TLSv1_2
    context.load_cert_chain(args.cert, args.key)
    server = ThreadingHTTPServer((args.bind, args.port), Handler)
    server.daemon_threads = True
    # The handshake on the connection's own thread (its first read), not in accept().
    server.socket = context.wrap_socket(server.socket, server_side=True, do_handshake_on_connect=False)
    print(f"serving https on {args.bind}:{args.port}", flush=True)
    server.serve_forever()


if __name__ == "__main__":
    main()
