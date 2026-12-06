"""保留 B7 TLS 客户端互操作和公开链的脱敏执行回执。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import socket
import ssl
import subprocess
import time
import _ssl


HOST = "www.mozilla.org"
FIXTURES = Path(__file__).resolve().parents[2] / "entry-20261204-b7-5/fixtures"
TEST = "tls::tests::b7_7a_openssl_interop"


def identity(path):
    with path.open("rb") as stream:
        sha256 = hashlib.file_digest(stream, "sha256").hexdigest()
    return {"path": str(path), "sha256": sha256, "bytes": path.stat().st_size}


def local(args, root):
    env = {key: value for key, value in os.environ.items()
           if key not in ("SSLKEYLOGFILE", "OPENSSL_MODULES", "OPENSSL_CONF_INCLUDE")}
    env["OPENSSL_CONF"] = os.devnull
    openssl = str(args.openssl.resolve())
    version = subprocess.check_output([openssl, "version", "-a"], env=env, timeout=10)
    (root / "version.stdout.log").write_bytes(version)
    if not re.match(rb"OpenSSL 4\.0\.4\b", version):
        raise ValueError("互操作需要 OpenSSL 4.0.4")
    with socket.socket() as reservation:
        reservation.bind(("127.0.0.1", 0))
        port = reservation.getsockname()[1]
    address = f"127.0.0.1:{port}"
    env["XIAO_B7_OPENSSL_PEER"] = address
    server = [openssl, "s_server", "-accept", address, "-tls1_3", "-alpn", "xiao-test/1.0",
              "-cert", str(FIXTURES / "server.der"), "-certform", "DER",
              "-key", str(FIXTURES / "server-key.pk8"), "-keyform", "DER",
              "-no_ticket", "-num_tickets", "0", "-rev", "-brief", "-naccept", "1"]
    client = [str(args.client.resolve()), TEST, "--exact", "--nocapture"]
    with subprocess.Popen(server, env=env, stdin=subprocess.DEVNULL,
                          stdout=subprocess.PIPE, stderr=subprocess.PIPE) as peer:
        try:
            probe = subprocess.run(client, env=env, capture_output=True, check=False, timeout=30)
        finally:
            if peer.poll() is None:
                try:
                    peer.wait(timeout=3)
                except subprocess.TimeoutExpired:
                    peer.kill()
            _, stderr = peer.communicate(timeout=5)
    # OpenSSL 只归档简报字段，省略其余诊断与任意会话数据。
    status_lines = [line for line in stderr.splitlines()
                    if re.fullmatch(rb"CONNECTION (?:ESTABLISHED|CLOSED)", line)
                    or re.fullmatch(rb"Protocol version: TLSv1\.3", line)
                    or re.fullmatch(rb"Ciphersuite: TLS_[A-Z0-9_]+", line)]
    (root / "server-summary.log").write_bytes(b"\n".join(status_lines) + b"\n")
    (root / "client.stdout.log").write_bytes(probe.stdout)
    (root / "client.stderr.log").write_bytes(probe.stderr)
    passed = (probe.returncode == 0 and peer.returncode == 0
              and b"test result: ok. 1 passed; 0 failed; 0 ignored;" in probe.stdout
              and b"protocol=TLS1.3 alpn=xiao-test/1.0 phase=closed" in probe.stdout)
    return {"status": "passed" if passed else "failed", "address": address,
            "openssl": identity(Path(openssl)), "client_test_binary": identity(args.client),
            "argv": {"client": client, "server": server},
            "exit": {"client": probe.returncode, "server": peer.returncode},
            "test_root": identity(FIXTURES / "root.der"),
            "test_leaf": identity(FIXTURES / "server.der")}


def chain_entry(cert):
    der = cert.public_bytes(_ssl.ENCODING_DER)
    info = cert.get_info()
    return {"sha256": hashlib.sha256(der).hexdigest(), "der_bytes": len(der),
            "subject": dict(field[0] for field in info["subject"]),
            "issuer": dict(field[0] for field in info["issuer"]),
            "not_before": info["notBefore"], "not_after": info["notAfter"]}


def public(args, root):
    endpoint = socket.getaddrinfo(HOST, 443, type=socket.SOCK_STREAM)[0][4]
    ip = endpoint[0]
    address = f"[{ip}]:443" if ":" in ip else f"{ip}:443"
    started = time.time_ns()
    argv = [str(args.client.resolve()), address]
    probe = subprocess.run(argv, capture_output=True, check=False, timeout=30)
    (root / "client.stdout.log").write_bytes(probe.stdout)
    (root / "client.stderr.log").write_bytes(probe.stderr)
    result = {"started_unix_ns": str(started), "hostname": HOST, "address": address,
              "client": identity(args.client), "argv": argv, "exit": probe.returncode,
              "status": "failed"}
    try:
        context = ssl.SSLContext(ssl.PROTOCOL_TLS_CLIENT)
        context.load_default_certs()
        context.minimum_version = context.maximum_version = ssl.TLSVersion.TLSv1_3
        context.set_alpn_protocols(["http/1.1"])
        with socket.create_connection((ip, 443), timeout=8) as stream:
            with context.wrap_socket(stream, server_hostname=HOST) as tls:
                companion = {"observed_unix_ns": str(time.time_ns()), "address": address,
                             "provider": ssl.OPENSSL_VERSION, "version": tls.version(),
                             "alpn": tls.selected_alpn_protocol(), "cipher": tls.cipher()[0],
                             "served_chain": [chain_entry(cert)
                                              for cert in tls._sslobj.get_unverified_chain()],
                             "verified_chain": [chain_entry(cert)
                                                for cert in tls._sslobj.get_verified_chain()]}
        result["companion"] = companion
        (root / "public-chain.log").write_text(json.dumps(companion, ensure_ascii=False, indent=2) + "\n",
                                               encoding="utf-8")
        if (probe.returncode == 0 and b"phase=open alpn=http/1.1" in probe.stdout
                and companion["version"] == "TLSv1.3" and companion["alpn"] == "http/1.1"
                and companion["served_chain"] and companion["verified_chain"]):
            result["status"] = "passed"
    except (OSError, AttributeError, ValueError) as error:
        result["companion_error"] = str(error)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("public", "local"))
    parser.add_argument("--client", type=Path, required=True)
    parser.add_argument("--openssl", type=Path)
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    if args.mode == "local" and args.openssl is None:
        parser.error("local 需要 --openssl")
    root = args.output_dir.resolve()
    root.mkdir(parents=True)
    try:
        result = (local if args.mode == "local" else public)(args, root)
    except (OSError, ValueError, subprocess.SubprocessError) as error:
        result = {"status": "failed", "error": str(error)}
    (root / "result.json").write_text(json.dumps(result, ensure_ascii=False, indent=2) + "\n",
                                      encoding="utf-8")
    print(result["status"])
    return int(result["status"] != "passed")


if __name__ == "__main__":
    raise SystemExit(main())
