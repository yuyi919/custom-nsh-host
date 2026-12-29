"""Time two isolated release builds of the experimental engine dependencies on Linux."""
import argparse
import os
from pathlib import Path
import subprocess
import tempfile
import time
import tomllib

ROOT = Path(__file__).resolve().parents[2]


def manifest(revision, name):
    return subprocess.check_output(["git", "show", f"{revision}:native/{name}"], cwd=ROOT, text=True)


def packages(lock):
    return {(p["name"], p["version"]) for p in tomllib.loads(lock)["package"]}


def build(root, engine, revision, offline):
    dependency = next(line for line in manifest(revision, "Cargo.toml").splitlines()
                      if line.startswith(engine + " = "))
    original = manifest(revision, "Cargo.lock")
    (root / "src").mkdir()
    (root / "src/lib.rs").write_text(f"pub use {engine} as engine;\n")
    (root / "Cargo.toml").write_text(
        '[package]\nname = "host-engine"\nversion = "0.1.0"\nedition = "2024"\npublish = false\n'
        f'\n[workspace]\n\n[dependencies]\n{dependency}\n')
    (root / "Cargo.lock").write_text(original)
    env = dict(os.environ, CARGO_TARGET_DIR=str(root / "target"), CARGO_PROFILE_RELEASE_LTO="off",
               CARGO_PROFILE_RELEASE_CODEGEN_UNITS="16", CARGO_PROFILE_RELEASE_STRIP="symbols",
               CARGO_BUILD_JOBS="2", CARGO_INCREMENTAL="0", RUST_MIN_STACK="268435456")
    for name in ("RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER", "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"):
        env.pop(name, None)
    # Resolve and fetch before timing. Keep exactly the versions from this host revision.
    cmd = ["cargo", "metadata", "--format-version", "1", "--filter-platform", "x86_64-unknown-linux-gnu"]
    if offline:
        cmd.append("--offline")
    subprocess.run(cmd, cwd=root, env=env, check=True, stdout=subprocess.DEVNULL)
    if packages((root / "Cargo.lock").read_text()) - packages(original) != {("host-engine", "0.1.0")}:
        raise ValueError("Dependency versions differ from the host")
    deps = subprocess.check_output(["cargo", "tree", "--locked", "--offline", "--edges", "normal,build",
                                    "--prefix", "none", "--format", "{p}"], cwd=root, env=env, text=True)
    count = len({line.removesuffix(" (*)") for line in deps.splitlines()}) - 1
    print(engine, count, "dependencies", flush=True)
    for phase in ("fresh", "cached"):
        start = time.perf_counter()
        subprocess.run(["cargo", "build", "--release", "--locked", "--offline"],
                       cwd=root, env=env, check=True)
        print(engine, phase, f"{time.perf_counter() - start:.3f} s", flush=True)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--offline", action="store_true", help="Use only previously fetched crate sources")
    args = parser.parse_args()
    for engine, revision in (("wasmi", "0483d2f"), ("wasmtime", "8059611")):
        with tempfile.TemporaryDirectory() as tmp:
            build(Path(tmp), engine, revision, args.offline)
