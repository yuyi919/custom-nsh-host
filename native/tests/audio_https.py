"""Send a test WAV over loopback TLS with a short-lived, isolated trust root."""
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
import ssl
import subprocess
import sys
import tempfile


class Audio(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path != "/probe.wav":
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Type", "audio/wav")
        self.end_headers()
        self.wfile.write(Path(sys.argv[1]).read_bytes())


with tempfile.TemporaryDirectory() as tmp:
    def openssl(*args):
        subprocess.run(["openssl", *args], cwd=tmp, stderr=subprocess.PIPE, check=True, timeout=15)

    openssl("req", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes",
            "-keyout", "ca.key", "-x509", "-days", "1", "-subj", "/CN=NSH audio test",
            "-addext", "basicConstraints=critical,CA:TRUE", "-out", "ca.pem")
    openssl("req", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes",
            "-keyout", "leaf.key", "-subj", "/CN=127.0.0.1", "-out", "leaf.csr")
    Path(tmp, "ext").write_text("subjectAltName=IP:127.0.0.1\nextendedKeyUsage=serverAuth\n")
    openssl("x509", "-req", "-in", "leaf.csr", "-days", "1", "-CA", "ca.pem",
            "-CAkey", "ca.key", "-CAcreateserial", "-extfile", "ext", "-out", "leaf.pem")
    ctx = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    ctx.load_cert_chain(Path(tmp, "leaf.pem"), Path(tmp, "leaf.key"))
    with HTTPServer(("127.0.0.1", 0), Audio) as server:
        server.socket = ctx.wrap_socket(server.socket, server_side=True)
        server.timeout = 10
        print(server.server_port, Path(tmp, "ca.pem"), flush=True)
        # Reject the untrusted chain first. Only the test client trusts this CA.
        server.handle_request()
        server.handle_request()
