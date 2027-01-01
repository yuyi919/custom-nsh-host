"""Exercise the packed SDK with the same TSX and Wasm bytes on NSH Native or Web."""
import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile

from pack_native import pack_sdk

ROOT = Path(__file__).resolve().parents[1]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target", choices=("web", "linux", "windows", "macos"))
    parser.add_argument("--runtime", type=Path, help="Native runtime directory containing platform folders")
    parser.add_argument("--out", type=Path, help="Web package output directory")
    args = parser.parse_args()
    env = os.environ.copy()
    env.setdefault("NSH_TOOLCHAIN_CACHE", str(ROOT / "playground/node_modules/.cache/nsh-host/toolchain"))
    if args.target == "web":
        if not args.out:
            parser.error("provide --out for Web")
        command = ["package", "--target", "web", "-o", str(args.out.resolve())]
    else:
        if not args.runtime or not (args.runtime / args.target).is_dir():
            parser.error("provide --runtime for the matching Native artifact")
        env["NSH_HOST_DIR"] = str(args.runtime.resolve().parent)
        command = ["test", "Probe.test.tsx", "--target", args.target, "-v"]

    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        # Test the actual npm export map without downloading a published host.
        with tarfile.open(pack_sdk(root, "v0.0.0-smoke", {})) as archive:
            archive.extractall(root, filter="data")
        scope = root / "node_modules/@yuyi919"
        scope.mkdir(parents=True)
        (root / "package").rename(scope / "nsh-host")
        shutil.copytree(ROOT / "smoke/wasm", root, dirs_exist_ok=True)
        data = list((ROOT / "native/tests/fixtures/counter.wasm").read_bytes())
        (root / "fixture.ts").write_text(f"export const counter = new Uint8Array({data});\n")
        (root / "nsh.json").write_text(json.dumps({
            "name": "WasmProbe", "id": "dev.baldron.wasm", "version": "1.0.0",
            "build": 1, "entry": "App.tsx",
        }))
        (root / "tsconfig.json").write_text(json.dumps({
            "extends": "./.nsh/tsconfig.json", "include": ["*.tsx", "fixture.ts"],
        }))
        for argv in (["check"], command):
            runner = ["node", scope / "nsh-host/bin/nsh-host.mjs"]
            if args.target != "web":
                runner.append("--require-host")
            else:
                env["NSH_BACKEND"] = "web"
            subprocess.run([*runner, *argv], cwd=root, env=env, check=True, timeout=300)


if __name__ == "__main__":
    main()
