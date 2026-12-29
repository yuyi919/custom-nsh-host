"""Compare the same TSX and trusted Wasm modules in two Linux NSH Native runtimes."""
import argparse
import base64
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
from statistics import median
import subprocess
import sys
import tarfile
import tempfile

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parents[1] / "ci"))
from pack_native import pack_sdk


def samples(archive):
    with tarfile.open(archive) as npm:
        js = npm.extractfile("package/dist/xxhash32.umd.min.js").read()
    match = re.search(rb'data:"(AGFzbQ[^"]+)"', js)
    if not match:
        raise ValueError("Missing embedded XXH32 module")
    xx = base64.b64decode(match[1], validate=True)
    if hashlib.sha256(xx).hexdigest() != "ca8f321127a0fa6764b32f0f90aca3071195ef09df0d812e724a5c46ed0a804a":
        raise ValueError("Expected the XXH32 module from hash-wasm@4.13.0")
    yield "xx", xx
    for name, target in (("mb", "wasm"), ("gc", "wasm-gc")):
        path = HERE / "ast/_build" / target / "release/build/ast.wasm"
        yield name, path.read_bytes()


def prepare(root, archive):
    with tarfile.open(pack_sdk(root, "v0.0.0-bench", {})) as package:
        package.extractall(root, filter="data")
    scope = root / "node_modules/@yuyi919"
    scope.mkdir(parents=True)
    (root / "package").rename(scope / "nsh-host")
    for name in ("App.tsx", "Probe.test.tsx"):
        shutil.copyfile(HERE / name, root / name)
    with (root / "data.ts").open("w") as out:
        for name, data in samples(archive):
            print(name, len(data), hashlib.sha256(data).hexdigest())
            print(f"export const {name} = new Uint8Array({len(data)});", file=out)
            for i in range(0, len(data), 512):
                print(f"{name}.set({list(data[i:i+512])}, {i});", file=out)
    (root / "nsh.json").write_text(json.dumps({
        "name": "WasmProbe", "id": "dev.baldron.wasm", "version": "1.0.0",
        "build": 1, "entry": "App.tsx",
    }))
    (root / "tsconfig.json").write_text(json.dumps({
        "extends": "./.nsh/tsconfig.json", "include": ["*.tsx", "data.ts"],
    }))
    subprocess.run(["nsh", "check"], cwd=root, check=True, timeout=90)


def measure(root, engine, runtime):
    cmd = ["nsh", "test", "Probe.test.tsx", "--target", "linux", "--release", "-v"]
    run = subprocess.run(cmd, cwd=root, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         text=True, timeout=90, env=dict(os.environ, NSH_RUNTIME=str(runtime)))
    lines = [line.split("WASM_BENCH ", 1)[1] for line in run.stdout.splitlines() if "WASM_BENCH " in line]
    if run.returncode or len(lines) != 1:
        raise RuntimeError(run.stdout[-3000:])
    result = json.loads(lines[0])
    if (result["managed"] is None) != (engine == "wasmi"):
        raise ValueError(f"Unexpected GC support for {engine}")
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ("wasmi", "wasmtime"):
        parser.add_argument("--" + engine, type=Path, required=True, help="Native runtime directory")
    parser.add_argument("--hash-wasm", type=Path, required=True, help="hash-wasm-4.13.0.tgz")
    parser.add_argument("--rounds", type=int, default=8)
    parser.add_argument("--jsonl", type=Path, help="Save measured rounds only")
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    engines = ["wasmi", "wasmtime"]
    runtimes = {k: getattr(args, k).resolve() for k in engines}
    hosts = [runtimes[k] / "linux/nsh-linux-host" for k in engines]
    if not all(path.is_file() and os.access(path, os.X_OK) for path in hosts):
        parser.error("Each runtime must contain an executable linux/nsh-linux-host")
    if hosts[0].samefile(hosts[1]):
        parser.error("Specify distinct hosts")
    if not args.hash_wasm.is_file():
        parser.error("Supply hash-wasm-4.13.0.tgz")
    rows = []
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        prepare(root, args.hash_wasm)
        for i in range(-1, args.rounds):
            for engine in (engines if i % 2 == 0 else reversed(engines)):
                result = measure(root, engine, runtimes[engine])
                if i >= 0:
                    rows.append(dict(engine=engine, round=i, **result))
                    print(engine, i + 1, "passed", flush=True)
    if args.jsonl:
        args.jsonl.write_text("".join(json.dumps(row) + "\n" for row in rows))
    print("engine module metric samples median_ms")
    for engine in engines:
        for module in ("plain", "xxh32", "managed"):
            group = [r[module] for r in rows if r["engine"] == engine and r[module]]
            if not group:
                continue
            for metric in group[0]:
                if metric == "hashes":
                    continue
                values = [g[metric] for g in group]
                if metric == "again":
                    values = [v for sample in values for v in sample]
                print(engine, module, metric, len(values), f"{median(values):.6f}")


if __name__ == "__main__":
    main()
