#!/usr/bin/env python3
import argparse
import http.server
import os
import re
import ssl
from functools import partial
from pathlib import Path


class StoreHandler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header("Accept-Ranges", "bytes")
        self.send_header("Access-Control-Allow-Origin", "*")
        # Evita que el cliente guarde en caché el catálogo actualizado por el empaquetador
        if self.path.split("?")[0].endswith(".json"):
            self.send_header("Cache-Control", "no-store, no-cache, must-revalidate, max-age=0")
        else:
            self.send_header("Cache-Control", "public, max-age=3600")
        super().end_headers()

    def list_directory(self, path):
        # Bloquea la exposición de carpetas como /packages/ o /icons/
        self.send_error(403, "Directory listing disabled")
        return None

    def send_head(self):
        # Soporte real para HTTP 206 Partial Content (útil para descargas reanudables en DOS)
        range_header = self.headers.get("Range")
        if not range_header:
            return super().send_head()

        path = self.translate_path(self.path)
        if os.path.isdir(path) or not os.path.exists(path):
            return super().send_head()

        m = re.match(r"bytes=(\d+)-(\d*)", range_header)
        if not m:
            return super().send_head()

        file_size = os.path.getsize(path)
        start = int(m.group(1))
        end = int(m.group(2)) if m.group(2) else file_size - 1

        if start >= file_size or start > end:
            self.send_error(416, "Requested Range Not Satisfiable")
            return None

        end = min(end, file_size - 1)
        length = end - start + 1

        f = open(path, "rb")
        f.seek(start)

        self.send_response(206)
        self.send_header("Content-Type", self.guess_type(path))
        self.send_header("Content-Range", f"bytes {start}-{end}/{file_size}")
        self.send_header("Content-Length", str(length))
        self.end_headers()
        self._range_remaining = length
        return f

    def copyfile(self, source, outputfile):
        remaining = getattr(self, "_range_remaining", None)
        if remaining is None:
            return super().copyfile(source, outputfile)

        bufsize = 65536
        while remaining > 0:
            chunk = source.read(min(bufsize, remaining))
            if not chunk:
                break
            outputfile.write(chunk)
            remaining -= len(chunk)
        self._range_remaining = None


def main():
    ap = argparse.ArgumentParser(description="L-SYSTEM DOS Store HTTP Server")
    ap.add_argument("--host", default="0.0.0.0")
    ap.add_argument("--port", type=int, default=8080)
    ap.add_argument("--dir", default="public")
    ap.add_argument("--https", action="store_true")
    ap.add_argument("--cert", default="")
    ap.add_argument("--key", default="")
    args = ap.parse_args()

    serve_dir = Path(args.dir).resolve()
    serve_dir.mkdir(parents=True, exist_ok=True)

    handler = partial(StoreHandler, directory=str(serve_dir))
    httpd = http.server.ThreadingHTTPServer((args.host, args.port), handler)

    if args.https:
        if not args.cert or not args.key:
            raise ValueError("Debes indicar --cert y --key cuando usas --https")
        ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        ctx.load_cert_chain(args.cert, args.key)
        httpd.socket = ctx.wrap_socket(httpd.socket, server_side=True)

    print(f"Serving {serve_dir} on {args.host}:{args.port} https={args.https}")
    httpd.serve_forever()


if __name__ == "__main__":
    main()

