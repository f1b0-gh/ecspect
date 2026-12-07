#!/usr/bin/env python3
"""Loopback-only static preview with an explicit deployment base; not a production server."""
import argparse
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('--directory', type=Path, default=Path('dist'))
parser.add_argument('--base', default='/')
parser.add_argument('--port', type=int, default=8787)
args = parser.parse_args()
root = args.directory.resolve(strict=True)
if not args.base.startswith('/') or not args.base.endswith('/') or any(p in {'.', '..'} for p in args.base.split('/')):
    parser.error('base must be an absolute URL prefix ending in /')

class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *pos, **kw):
        super().__init__(*pos, directory=str(root), **kw)

    def do_GET(self):
        path = urlsplit(self.path).path
        if not path.startswith(args.base):
            self.send_error(404)
            return
        self.path = '/' + path[len(args.base):]
        super().do_GET()

    def do_HEAD(self):
        path = urlsplit(self.path).path
        if not path.startswith(args.base):
            self.send_error(404)
            return
        self.path = '/' + path[len(args.base):]
        super().do_HEAD()

print(f'http://127.0.0.1:{args.port}{args.base}', flush=True)
ThreadingHTTPServer(('127.0.0.1', args.port), Handler).serve_forever()
