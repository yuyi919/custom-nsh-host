"""Linux NSH host startup and resident memory with a trusted, prebuilt MoonBit fixture."""
import argparse
import json
import math
import os
from pathlib import Path
import random
import select
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
APP = '''
import { mount, signal, Text, nativeModule } from "nsh";
const output = signal("Blank");
mount(() => <Text>{output()}</Text>);
'''
PARSE = '''
import { instantiateWasm } from "./wasm.mjs";
import { bytes } from "./fixture";
async function main() {
  const vm = await instantiateWasm(bytes, nativeModule);
  const offset = vm.call("prepare");
  const data = new TextEncoder().encode("报价 + 2 * (数量 - 3)");
  vm.write(offset, data);
  const n = vm.call("parse", data.length);
  const tree = JSON.parse(new TextDecoder().decode(vm.read(131072, n)));
  if (tree.left.name !== "报价" || tree.op !== "+" || tree.right.op !== "*" ||
      tree.right.left.value !== 2 || tree.right.right.op !== "-" ||
      tree.right.right.left.name !== "数量" || tree.right.right.right.value !== 3) {
    throw Error("bad AST");
  }
  output.set(tree.left.name);
  console.log("PROBE_READY");
  // Keep the instance alive across the RSS/PSS sample and check it again afterwards.
  setTimeout(() => {
    console.log("PROBE_HELD " + vm.read(131072, 1)[0]);
    vm.dispose();
  }, 500);
}
main().catch(e => console.log("PROBE_ERROR " + String(e)));
'''


def bundle(root, case):
    app = root / case
    app.mkdir()
    (app / "nsh.json").write_text(json.dumps({
        "name": "WasmProbe", "id": "dev.baldron.cost", "version": "1.0.0",
        "build": 1, "entry": "App.tsx",
    }))
    code = APP + 'console.log("PROBE_READY");'
    if case != "blank":
        code = APP + PARSE
        shutil.copyfile(ROOT / "sdk/lib/wasm.mjs", app / "wasm.mjs")
        data = (HERE / "ast/_build" / case / "release/build/ast.wasm").read_bytes()
        with (app / "fixture.ts").open("w") as out:
            print(f"export const bytes = new Uint8Array({len(data)});", file=out)
            for i in range(0, len(data), 512):
                print(f"bytes.set({list(data[i:i+512])}, {i});", file=out)
    (app / "App.tsx").write_text(code, encoding="utf8")
    subprocess.run(["nsh", "build", "--release", "-o", "out"], cwd=app, check=True,
                   stdout=sys.stderr, timeout=90)
    return app / "out/bundle.nshc"


def wait_for(pipe, marker, log):
    deadline = time.perf_counter() + 10
    while marker not in log:
        remaining = deadline - time.perf_counter()
        if remaining <= 0 or not select.select([pipe], [], [], remaining)[0]:
            raise TimeoutError(log[-512:])
        chunk = os.read(pipe.fileno(), 8192)
        log.extend(chunk)
        if not chunk or b"PROBE_ERROR" in log:
            raise RuntimeError(log[-512:])


def measure(host, path, keep_alive):
    with tempfile.TemporaryDirectory() as data:
        cmd = [host, "--bundle", path, "--data-dir", data, "--app-id", "dev.baldron.cost"]
        log = bytearray()
        start = time.perf_counter_ns()
        with subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, bufsize=0) as p:
            try:
                wait_for(p.stdout, b"PROBE_READY", log)
                ready = time.perf_counter_ns()
                time.sleep(0.15)
                lines = Path(f"/proc/{p.pid}/smaps_rollup").read_text().splitlines()
                sample_ms = (time.perf_counter_ns() - ready) / 1e6
                if keep_alive:
                    if sample_ms >= 450:
                        raise RuntimeError("Late memory sample, rerun on an idle machine")
                    wait_for(p.stdout, b"PROBE_HELD 123", log)
                mem = {s.split(":")[0]: int(s.split()[1]) for s in lines
                       if s.startswith(("Rss:", "Pss:", "Swap:"))}
                return {"ms": (ready - start) / 1e6, "sample_ms": sample_ms,
                        "rss_kib": mem["Rss"], "pss_kib": mem["Pss"], "swap_kib": mem["Swap"]}
            finally:
                if p.poll() is None:
                    p.terminate()
                    try:
                        p.wait(timeout=2)
                    except subprocess.TimeoutExpired:
                        p.kill()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for engine in ("wasmi", "wasmtime"):
        parser.add_argument("--" + engine, type=Path, required=True, help="Native runtime directory")
    parser.add_argument("--rounds", type=int, default=30)
    parser.add_argument("--jsonl", type=Path, help="Save measured rounds only")
    args = parser.parse_args()
    if args.rounds < 1:
        parser.error("--rounds must be positive")
    hosts = {name: (getattr(args, name) / "linux/nsh-linux-host").resolve(strict=True)
             for name in ("wasmi", "wasmtime")}
    if hosts["wasmi"].samefile(hosts["wasmtime"]):
        parser.error("Specify distinct hosts")
    rng = random.Random(2306)
    rows = []
    with tempfile.TemporaryDirectory() as tmp:
        paths = {k: bundle(Path(tmp), k) for k in ("blank", "wasm", "wasm-gc")}
        pairs = [(e, k) for e in hosts for k in paths if (e, k) != ("wasmi", "wasm-gc")]
        for index in range(-2, args.rounds):
            rng.shuffle(pairs)
            for engine, case in pairs:
                sample = measure(hosts[engine], paths[case], case != "blank")
                if index >= 0:
                    rows.append(dict(engine=engine, case=case, round=index, **sample))
    if args.jsonl:
        args.jsonl.write_text("".join(json.dumps(row) + "\n" for row in rows))
    print("engine target n p50_ms p95_ms median_RSS_MiB median_PSS_MiB max_swap_KiB")
    for engine, case in sorted(pairs):
        group = [r for r in rows if r["engine"] == engine and r["case"] == case]
        times = sorted(r["ms"] for r in group)
        p95 = times[math.ceil(0.95 * len(times)) - 1]
        memory = [statistics.median(r[key] for r in group) / 1024 for key in ("rss_kib", "pss_kib")]
        print(engine, case, len(times), f"{statistics.median(times):.2f}", f"{p95:.2f}",
              *(f"{v:.2f}" for v in memory), max(r["swap_kib"] for r in group))


if __name__ == "__main__":
    main()
