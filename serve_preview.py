#!/usr/bin/env python3
import http.server
import mimetypes
import os
import posixpath
import socketserver
import sys
import urllib.parse
import webbrowser

PORT = 8080
ROOT_DIR = os.path.dirname(os.path.abspath(__file__))
WEB_DIR = os.path.join(ROOT_DIR, "web")
ASSETS_DIR = os.path.join(ROOT_DIR, "assets")

mimetypes.add_type("application/wasm", ".wasm")
mimetypes.add_type("text/javascript", ".js")
mimetypes.add_type("text/plain", ".wesl")
mimetypes.add_type("text/plain", ".wgsl")
mimetypes.add_type("audio/ogg", ".ogg")
mimetypes.add_type("model/gltf-binary", ".glb")
mimetypes.add_type("model/gltf+json", ".gltf")


class QuietMarineHandler(http.server.SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=WEB_DIR, **kwargs)

    def translate_path(self, path):
        # Cross-platform /assets/ mapping directly to <repo_root>/assets/ (no Unix symlink required on Windows!)
        parsed = urllib.parse.unquote(path.split("?", 1)[0].split("#", 1)[0])
        norm = posixpath.normpath(parsed)
        if norm == "/assets" or norm.startswith("/assets/"):
            rel = norm[len("/assets"):].lstrip("/")
            return os.path.join(ASSETS_DIR, *rel.split("/")) if rel else ASSETS_DIR
        return super().translate_path(path)

    def end_headers(self):
        self.send_header("Cache-Control", "no-cache")
        self.send_header("Access-Control-Allow-Origin", "*")
        super().end_headers()

    def log_message(self, format, *args):
        pass


class ThreadedHTTPServer(socketserver.ThreadingMixIn, http.server.HTTPServer):
    daemon_threads = True
    allow_reuse_address = True


if __name__ == "__main__":
    url = f"http://localhost:{PORT}"
    with ThreadedHTTPServer(("0.0.0.0", PORT), QuietMarineHandler) as httpd:
        print(f"Abyssal Wake WASM Preview actif sur {url}", flush=True)
        if "--no-browser" not in sys.argv:
            try:
                webbrowser.open(url)
            except Exception:
                pass
        httpd.serve_forever()
