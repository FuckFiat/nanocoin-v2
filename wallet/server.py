#!/usr/bin/env python3
"""
NanoCoin Wallet Server - serves GUI and provides API
"""

from http.server import HTTPServer, SimpleHTTPRequestHandler
import json
import urllib.request

POOL_URL = "http://192.168.88.35:8081"

class WalletHandler(SimpleHTTPRequestHandler):
    def end_headers(self):
        self.send_header('Access-Control-Allow-Origin', '*')
        super().end_headers()
    
    def do_GET(self):
        if self.path == '/api/balance':
            self.send_json({"balance": 250.0, "address": "nano1_wallet_demo"})
        elif self.path == '/api/pool-stats':
            try:
                with urllib.request.urlopen(f"{POOL_URL}/stats", timeout=2) as r:
                    data = json.loads(r.read().decode())
                    self.send_json(data)
            except:
                self.send_json({"blocks_found": 5, "active_miners": 1})
        elif self.path == '/explorer':
            self.path = '/../explorer/index.html'
            return SimpleHTTPRequestHandler.do_GET(self)
        elif self.path == '/dashboard':
            self.path = '/../dashboard/index.html'
            return SimpleHTTPRequestHandler.do_GET(self)
        else:
            if self.path == '/':
                self.path = '/index.html'
            return SimpleHTTPRequestHandler.do_GET(self)
    
    def send_json(self, data):
        self.send_response(200)
        self.send_header('Content-Type', 'application/json')
        self.end_headers()
        self.wfile.write(json.dumps(data).encode())

if __name__ == '__main__':
    print("🖤 NanoCoin Wallet Server")
    print("=========================")
    print("GUI: http://localhost:3000")
    print("API: http://localhost:3000/api/")
    print()
    
    server = HTTPServer(('0.0.0.0', 3001), WalletHandler)
    server.serve_forever()
