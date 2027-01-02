"""One WSS golden exchange over an independent TLS 1.3 loopback server."""

import base64
import hashlib
from pathlib import Path
import socket
import ssl
from tempfile import TemporaryDirectory

ROOT = Path(__file__).resolve().parents[3]
FIXTURES = ROOT / "docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures"
NAME = "server.xiao.test"
GUID = b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11"


def require_sni(_stream, name, _context):
    if name != NAME:
        return ssl.ALERT_DESCRIPTION_UNRECOGNIZED_NAME


def context():
    tls = ssl.SSLContext(ssl.PROTOCOL_TLS_SERVER)
    tls.minimum_version = ssl.TLSVersion.TLSv1_3
    tls.maximum_version = ssl.TLSVersion.TLSv1_3
    tls.set_alpn_protocols(["http/1.1"])
    tls.sni_callback = require_sni
    tls.num_tickets = 0
    with TemporaryDirectory(prefix="xiao-wss-peer-") as directory:
        cert = Path(directory) / "server.pem"
        key = Path(directory) / "key.pem"
        cert.write_text(ssl.DER_cert_to_PEM_cert((FIXTURES / "server.der").read_bytes()), encoding="ascii")
        key_body = base64.encodebytes((FIXTURES / "server-key.pk8").read_bytes()).decode("ascii")
        key.write_text(f"-----BEGIN PRIVATE KEY-----\n{key_body}-----END PRIVATE KEY-----\n", encoding="ascii")
        tls.load_cert_chain(cert, key)
    return tls


def exchange(stream, port):
    assert stream.version() == "TLSv1.3"
    assert stream.selected_alpn_protocol() == "http/1.1"
    with stream.makefile("rb") as plain:
        first = plain.readline(4096)
        assert first == b"GET /echo HTTP/1.1\r\n"
        headers = {}
        for _ in range(6):
            line = plain.readline(4096)
            if line == b"\r\n":
                break
            name, value = line.rstrip(b"\r\n").split(b": ", 1)
            assert name not in headers
            headers[name] = value
        else:
            raise AssertionError("Upgrade header did not end")
        assert headers[b"Host"] == f"{NAME}:{port}".encode("ascii")
        assert headers[b"Upgrade"] == b"websocket"
        assert headers[b"Connection"] == b"Upgrade"
        assert headers[b"Sec-WebSocket-Version"] == b"13"
        key = headers[b"Sec-WebSocket-Key"]
        assert len(base64.b64decode(key, validate=True)) == 16
        accept = base64.b64encode(hashlib.sha1(key + GUID).digest())
        stream.sendall(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n"
                       b"Connection: Upgrade\r\nSec-WebSocket-Accept: " + accept + b"\r\n\r\n")
        for kind, payload in [(1, b"hello"), (2, b"\x00\xff"), (9, b"*"), (8, b"\x03\xe8")]:
            assert plain.read(2) == bytes([0x80 | kind, 0x80 | len(payload)])
            mask = plain.read(4)
            body = plain.read(len(payload))
            assert bytes(byte ^ mask[index % 4] for index, byte in enumerate(body)) == payload
            response = 10 if kind == 9 else kind
            stream.sendall(bytes([0x80 | response, len(payload)]) + payload)
    with stream.unwrap():
        pass


def main():
    tls = context()
    with socket.socket(socket.AF_INET, socket.SOCK_STREAM) as listener:
        listener.bind(("127.0.0.1", 0))
        listener.listen(1)
        listener.settimeout(8)
        port = listener.getsockname()[1]
        print(port, flush=True)
        raw, address = listener.accept()
        with raw:
            assert address[0] == "127.0.0.1"
            raw.settimeout(8)
            with tls.wrap_socket(raw, server_side=True, suppress_ragged_eofs=False) as stream:
                exchange(stream, port)
    print(f"{ssl.OPENSSL_VERSION}: TLSv1.3 http/1.1, SNI, WebSocket Close and TLS close_notify")


if __name__ == "__main__":
    main()
