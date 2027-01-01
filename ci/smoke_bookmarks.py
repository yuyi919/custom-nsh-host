"""Exercise Folio with the extracted custom Native artifact and a system browser."""
import os
from pathlib import Path
import subprocess
import tarfile
import tempfile

WINDOWS = os.name == "nt"


def smoke(root):
    platform = "windows" if WINDOWS else "linux"
    with tarfile.open(f"dist/dschat-native-{platform}-x64.tar.gz") as archive:
        archive.extractall(root / "host", filter="data")
    env = dict(os.environ, NSH_HOST_DIR=str(root / "host"), GSK_RENDERER="cairo",
               CARGO_TARGET_DIR=str(root / "target"), CARGO_PROFILE_TEST_DEBUG="0")
    app = ["node", "examples/bookmarks"]
    prefix = [] if WINDOWS else ["xvfb-run", "-a", "dbus-run-session", "--"]
    # The reader must also work on a Windows machine without Cargo. Make any
    # accidental Cargo build fail before the tool or its cache exists.
    blocked = root / "not-a-cargo-directory"
    blocked.touch()
    reader = dict(env, CARGO_TARGET_DIR=str(blocked))
    subprocess.run(app + ["setup", "--no-tool"], env=reader, check=True, timeout=300)
    subprocess.run(prefix + app + ["test", "--no-tool"], env=reader, check=True, timeout=400)
    # Keep the processor's Cargo workspace and compiler cache out of host artifacts.
    subprocess.run(["cargo", "test", "--manifest-path", "examples/bookmarks/Cargo.toml", "--locked",
                    "--bin", "folio-tool", "--", "--include-ignored", "--test-threads=1"],
                   env=env, check=True, timeout=1500)
    for command in ("setup", "check", "build"):
        subprocess.run(app + [command], env=env, check=True, timeout=900)
    subprocess.run(prefix + app + ["test"], env=env, check=True, timeout=400)


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        smoke(Path(tmp))
