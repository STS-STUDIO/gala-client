#!/usr/bin/env python3
"""Re-stamp a tauri/minisign updater signature with the key id that builds up to 0.70.18 embed.

Those builds shipped the public key with a mistyped key id (RWQF... instead of RWQf...), so
they refuse every correctly stamped signature with "created with a different key". The public
key bytes are identical, and the key id is not covered by the signature, so rewriting the 8 id
bytes lets them verify the same file with the same genuine signature.

usage: stamp-legacy-signature.py <sig-file-or-base64>   -> prints the re-stamped base64 signature
"""
import base64
import os
import sys

LEGACY_PUBKEY = (
    "dW50cnVzdGVkIGNvbW1lbnQ6IG1pbmlzaWduIHB1YmxpYyBrZXk6IEM2Mzc0QjVGRERFRDIyMUYKUldRRkl1M2RY"
    "MHMzeG5PcFZ6RWRFNEhraHhualdzSTg0aFU1S3FtUk9ORXV3am1NdXVRUG04UkMK"
)


def key_id_of_pubkey(wrapped: str) -> bytes:
    text = base64.b64decode(wrapped).decode().split("\n")
    return base64.b64decode(text[1])[2:10]


def restamp(wrapped_sig: str, key_id: bytes) -> str:
    lines = base64.b64decode(wrapped_sig.strip()).decode().split("\n")
    payload = bytearray(base64.b64decode(lines[1]))
    assert payload[:2] in (b"ED", b"Ed"), "not a minisign signature"
    payload[2:10] = key_id
    lines[1] = base64.b64encode(bytes(payload)).decode()
    return base64.b64encode("\n".join(lines).encode()).decode()


def main() -> None:
    arg = sys.argv[1]
    sig = open(arg).read() if os.path.exists(arg) else arg
    print(restamp(sig, key_id_of_pubkey(LEGACY_PUBKEY)))


if __name__ == "__main__":
    main()
