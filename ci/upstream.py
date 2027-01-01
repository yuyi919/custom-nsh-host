"""Reproducible inputs shared by preparation, packing and the CLI smoke test."""

import hashlib
import json
import os
from pathlib import Path
import subprocess

TOOLCHAINS = json.loads((Path(__file__).resolve().parents[1] / "sdk/lib/toolchains.json").read_text())
NSH_VERSION = TOOLCHAINS["current"]
NSH_REV = "9b9260cd8ce04e797729e424c6188f79715bce85"

# This release only declares NSH 0.10 dependencies. prepare.py retargets the
# manifest of the verified crate, leaving the upstream Rust sources untouched.
GHOSTTY = {
    "name": "nsh-ghostty",
    "version": "0.10.0",
    "checksum": "12febb1fc05f4a7d6f3a13e445cdb5475a9b061a741110d0a101bd8765fc8aac",
}


def source_url(package):
    name, version = package["name"], package["version"]
    return f"https://static.crates.io/crates/{name}/{name}-{version}.crate"


def crate(package):
    filename = source_url(package).rsplit("/", 1)[-1]
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    cache = next((home / "registry/cache").glob(f"index.crates.io-*/{filename}"), None)
    # The prepared Ghostty source is a path dependency. Cargo will not cache it.
    prepared = Path(__file__).resolve().parents[1] / ".nsh-deps" / filename
    if package == GHOSTTY and prepared.is_file():
        cache = prepared
    data = cache.read_bytes() if cache else subprocess.check_output(
        ["curl", "-qfsSL", "--retry", "3", "--max-time", "120", source_url(package)]
    )
    if hashlib.sha256(data).hexdigest() != package["checksum"]:
        raise ValueError("Unexpected archive for " + filename)
    if package == GHOSTTY and not prepared.exists():
        prepared.parent.mkdir(parents=True, exist_ok=True)
        prepared.write_bytes(data)
    return data
