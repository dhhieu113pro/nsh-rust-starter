"""Local two-release E2E server. Swap the symlink for an atomic rehearsal."""
import argparse
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

p = argparse.ArgumentParser()
p.add_argument("root", type=Path)
p.add_argument("--port", type=int, default=9181)
args = p.parse_args()

class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *params, **kw):
        super().__init__(*params, directory=str(args.root), **kw)

    def do_GET(self):
        path = urlsplit(self.path).path
        active = args.root.resolve()
        if path == "/" and not (active / "index.html").exists():
            payload = b"Vie AI homepage fixture (unchanged)"
            self.send_response(200)
            self.send_header("Content-Type", "text/html; charset=utf-8")
            self.send_header("Content-Length", str(len(payload)))
            self.end_headers()
            self.wfile.write(payload)
            return
        if path in ("/pos", "/pos/"):
            self.path = "/pos/index.html" if (active / "pos").is_dir() else "/pos"
        super().do_GET()

    def guess_type(self, path):
        return "text/html; charset=utf-8" if Path(path).name == "pos" else super().guess_type(path)

ThreadingHTTPServer(("127.0.0.1", args.port), Handler).serve_forever()
