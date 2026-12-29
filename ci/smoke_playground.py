"""Exercise the packaged Native runtime with the unmodified NSH CLI."""
import hashlib
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import zipfile

from virtual_audio import output, verify_signal

WINDOWS = os.name == "nt"


def install_cli(root):
    name, expected = (
        ("nsh-windows-x86_64.zip", "2afa06c3d2514c062a7b02d7acec1a3ff6bdd8a3187b9dc40cc804e23681c8d2")
        if WINDOWS else
        ("nsh-linux-x86_64.tar.gz", "e3cf02629ba3efc781f76a60a29b7a85d89c5fba700dc868f346136f987e7f01")
    )
    cli = root / name
    subprocess.run(["curl", "-qfsSL", "--retry", "3", "--max-time", "180", "-o", cli,
                    "https://github.com/longbridge/nsh/releases/download/v0.10.0/" + name], check=True)
    if hashlib.sha256(cli.read_bytes()).hexdigest() != expected:
        raise ValueError("Wrong NSH CLI checksum")
    if WINDOWS:
        with zipfile.ZipFile(cli) as archive:
            archive.extractall(root / "cli")
    else:
        with tarfile.open(cli) as archive:
            archive.extractall(root / "cli", filter="data")
    return root / "cli/nsh/bin"


def smoke(root):
    platform = "windows" if WINDOWS else "linux"
    with tarfile.open(f"dist/dschat-native-{platform}-x64.tar.gz") as archive:
        archive.extractall(root / "host", filter="data")
    env = dict(os.environ, NSH_HOST_DIR=str(root / "host"), GSK_RENDERER="cairo",
               PLAYGROUND_REQUIRE_GIT="1")
    env["PATH"] = str(install_cli(root)) + os.pathsep + env["PATH"]
    for command in ("check", "build"):
        subprocess.run(["node", "playground", command], env=env, check=True, timeout=300)
    with output(env) as settings:
        if not WINDOWS:
            subprocess.run(["cargo", "test", "--locked", "--release", "--manifest-path", "native/Cargo.toml",
                            "--lib", "--", "--include-ignored", "--show-output"], env=settings, check=True, timeout=3600)
        prefix = [] if WINDOWS else ["xvfb-run", "-a", "dbus-run-session", "--"]
        with verify_signal(settings):
            subprocess.run(prefix + ["node", "playground", "test"], env=settings, check=True, timeout=300)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        smoke(Path(tmp))
