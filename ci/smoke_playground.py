"""Exercise the packaged Native runtime with the unmodified NSH CLI."""
import hashlib
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile
import zipfile

from upstream import CLI_SHA256, NSH_VERSION
from virtual_audio import output, verify_signal

WINDOWS = os.name == "nt"


def install_cli(root):
    name = "nsh-windows-x86_64.zip" if WINDOWS else "nsh-linux-x86_64.tar.gz"
    expected = CLI_SHA256[name]
    cli = root / name
    subprocess.run(["curl", "-qfsSL", "--retry", "3", "--max-time", "180", "-o", cli,
                    f"https://github.com/longbridge/nsh/releases/download/v{NSH_VERSION}/" + name], check=True)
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
    cli = install_cli(root)
    env["PATH"] = str(cli) + os.pathsep + env["PATH"]
    for command in ("check", "build"):
        subprocess.run(["node", "playground", command], env=env, check=True, timeout=300)
    subprocess.run([cli / ("nsh.exe" if WINDOWS else "nsh"), "test", "Tray.test.tsx"],
                   cwd="playground", env=env, check=True, timeout=90)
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
