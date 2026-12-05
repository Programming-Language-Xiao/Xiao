"""重建只用于 B7 进程内 TLS 对端的 Ed25519 证书夹具。使用 OpenSSL 3.5+。"""

import base64
import gzip
import hashlib
from pathlib import Path
import subprocess
import tempfile
import textwrap


FIXTURES = Path(__file__).resolve().parent / "fixtures"
PKCS8_EC = "EC"
VALIDITY = ["-not_before", "20261201000000Z", "-not_after", "20261215000000Z"]


def openssl(*args, cwd):
    subprocess.run(["openssl", *args], cwd=cwd, check=True)


def key(name, directory):
    """生成 P-256 测试私钥（PKCS#8 DER），由 rustls ring provider 直接支持。"""
    openssl("genpkey", "-algorithm", PKCS8_EC, "-pkeyopt", "ec_paramgen_curve:P-256",
            "-outform", "DER", "-out", f"{name}.pk8", cwd=directory)
    openssl("req", "-new", "-key", f"{name}.pk8", "-keyform", "DER",
            "-subj", f"/CN={name}", "-out", f"{name}.csr", cwd=directory)


def issue(directory, subject, issuer, serial, dest, ca, padding=0):
    """用独立签发者签发证书，填充使用未知的非关键扩展。"""
    extensions = (
        "basicConstraints=critical,CA:TRUE\nkeyUsage=critical,keyCertSign,cRLSign\n"
        if ca else "basicConstraints=critical,CA:FALSE\nkeyUsage=critical,digitalSignature\n"
        "extendedKeyUsage=serverAuth\nsubjectAltName=DNS:server.xiao.test\n"
    )
    if padding:
        if padding <= 0xFF:
            length = f"81:{padding:02x}"
        elif padding <= 0xFFFF:
            length = f"82:{padding:04x}"
        else:
            length = f"83:{padding:06x}"
        extensions += "1.2.3.4.5=DER:04:" + length + ":a5" * padding + "\n"
    (directory / "ext.cnf").write_text(extensions, encoding="ascii")
    signing = ["-signkey", f"{issuer}.pk8", "-keyform", "DER"] if subject == issuer else [
        "-CA", f"{issuer}.der", "-CAform", "DER", "-CAkey", f"{issuer}.pk8", "-CAkeyform", "DER",
    ]
    openssl("x509", "-req", "-in", f"{subject}.csr", *signing, *VALIDITY,
            "-set_serial", str(serial), "-extfile", "ext.cnf", "-outform", "DER",
            "-out", f"{dest}.der", cwd=directory)
    return (directory / f"{dest}.der").read_bytes()


def pem(der):
    return "\n".join(["-----BEGIN CERTIFICATE-----",
                      *textwrap.wrap(base64.b64encode(der).decode(), 64),
                      "-----END CERTIFICATE-----", ""])


def main():
    FIXTURES.mkdir(exist_ok=True)
    with tempfile.TemporaryDirectory() as temp:
        directory = Path(temp)
        names = [f"B7-CA-{index}" for index in range(8)]
        leaf = "server.xiao.test"
        for name in [*names, leaf]:
            key(name, directory)
        cas = [issue(directory, name, names[max(0, index - 1)], 1 + index, name, True)
               for index, name in enumerate(names)]
        leaves = [issue(directory, leaf, names[depth], 20 + depth, f"leaf-{depth}", False)
                  for depth in (6, 7)]
        (FIXTURES / "chain.pem").write_text("".join(map(pem, cas + leaves)),
                                           encoding="ascii", newline="\n")
        (FIXTURES / "leaf.pk8").write_bytes((directory / f"{leaf}.pk8").read_bytes())
        # TLS 1.3 Certificate 消息体含 4 字节上下文及链长度，再为每张证书计 5 字节。
        overhead = 4 + 5 * 7 + sum(map(len, cas[1:7]))
        padded = issue(directory, leaf, names[6], 60, "padded", False, 60_000)
        base = len(padded)
        for size in (60_000, 70_000):
            padding = max(0, size - overhead - base)
            for _ in range(8):
                der = issue(directory, leaf, names[6], 60, "padded", False, padding)
                delta = size - overhead - len(der)
                if delta == 0:
                    break
                padding += delta
            assert overhead + len(der) == size, (size, overhead, len(der))
            (FIXTURES / f"leaf-{size}.der.gz").write_bytes(gzip.compress(der, mtime=0))


if __name__ == "__main__":
    main()
