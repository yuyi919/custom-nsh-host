"""Exercise the packaged Native runtime with the unmodified NSH CLI."""
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

from smoke_sdk import smoke_sdk
from virtual_audio import output, verify_signal

WINDOWS = os.name == "nt"


def smoke(root):
    platform = "windows" if WINDOWS else "linux"
    with tarfile.open(f"dist/dschat-native-{platform}-x64.tar.gz") as archive:
        archive.extractall(root / "host", filter="data")
    env = dict(os.environ, NSH_HOST_DIR=str(root / "host"), GSK_RENDERER="cairo",
               PLAYGROUND_REQUIRE_GIT="1")
    smoke_sdk(root)
    for command in ("check", "build"):
        subprocess.run(["node", "playground", command], env=env, check=True, timeout=300)
    subprocess.run(["node", "../sdk/bin/nsh-host.mjs", "test", "Tray.test.tsx", "--require-host"],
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
