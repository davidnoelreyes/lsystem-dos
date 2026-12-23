#!/usr/bin/env python3
import argparse, http.server, os, ssl
from functools import partial

class Handler(http.server.SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header('Accept-Ranges', 'bytes')
        self.send_header('Access-Control-Allow-Origin', '*')
        super().end_headers()

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument('--host', default='0.0.0.0')
    ap.add_argument('--port', type=int, default=8080)
    ap.add_argument('--dir', default='store-server/public')
    ap.add_argument('--https', action='store_true')
    ap.add_argument('--cert', default='')
    ap.add_argument('--key', default='')
    args = ap.parse_args()
    os.chdir(args.dir)
    httpd = http.server.ThreadingHTTPServer((args.host, args.port), Handler)
    if args.https:
        ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
        ctx.load_cert_chain(args.cert, args.key)
        httpd.socket = ctx.wrap_socket(httpd.socket, server_side=True)
    print(f"Serving {args.dir} on {args.host}:{args.port} https={args.https}")
    httpd.serve_forever()

if __name__ == '__main__':
    main()
