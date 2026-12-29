"""One-off manual experiment. Verify two previously built pinned inputs and the local SDK."""
import base64
import gzip
import hashlib
import io
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile
import zipfile

from pack_native import pack_sdk

ROOT = Path(__file__).resolve().parents[1]
CLI_URL = "https://github.com/longbridge/nsh/releases/download/v0.10.0/nsh-windows-x86_64.zip"
CLI_SHA = "2afa06c3d2514c062a7b02d7acec1a3ff6bdd8a3187b9dc40cc804e23681c8d2"
ZIP_SHA = "62416e517a1d5f72f5f0ad2aa6418b0c7e3af54880bf398f97cd2ad502ed9376"
HOST_SHA = "f1fe10f706d23a56a6f6b8dcde87519293a4273f2b8cf9e87698c5b096684add"


def checked(data, expected):
    if hashlib.sha256(data).hexdigest() != expected:
        raise ValueError("SHA-256 mismatch")
    print("Verified SHA-256", expected, flush=True)
    return data


def samples():
    event = json.loads(Path(os.environ["GITHUB_EVENT_PATH"]).read_text(encoding="utf-8"))
    payload = base64.b64decode(event["inputs"]["wasm_modules"], validate=True)
    pair = gzip.decompress(checked(payload, "2e8cecb911e738fd7797817b7aaba4046510efb7a4c1f9e6a233a19af82e96d3"))
    return {
        "mb": checked(pair[:25035], "24c6cde446c7457170838e767f371f4f80874208dec1f84444116fabcec57f7b"),
        "gc": checked(pair[25035:], "8e2834efb41d4a1d7bc381f17af675f8d61b7254f3fd0cce39a88c8191332183"),
        "refs": (ROOT / "native/tests/fixtures/gc.wasm").read_bytes(),
    }


def prepare(app):
    app.mkdir()
    with tarfile.open(pack_sdk(app, "v0.0.0-smoke", {})) as archive:
        archive.extractall(app, filter="data")
    scope = app / "node_modules/@yuyi919"
    scope.mkdir(parents=True)
    (app / "package").rename(scope / "nsh-host")
    with (app / "data.ts").open("w") as output:
        for name, data in samples().items():
            print(f"export const {name} = new Uint8Array({len(data)});", file=output)
            for i in range(0, len(data), 512):
                print(f"{name}.set({list(data[i:i+512])}, {i});", file=output)
    (app / "nsh.json").write_text(json.dumps({
        "name": "WasmProbe", "id": "dev.baldron.wasm", "version": "1.0.0",
        "build": 1, "entry": "App.tsx",
    }))
    (app / "tsconfig.json").write_text(json.dumps({
        "extends": "./.nsh/tsconfig.json", "include": ["*.tsx", "data.ts"],
    }))
    (app / "App.tsx").write_text(APP, encoding="utf8")
    (app / "Probe.test.tsx").write_text(PROBE, encoding="utf8")


def main():
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        cli = root / "cli.zip"
        subprocess.run(["curl.exe", "-fLsS", "--retry", "3", "-o", cli, CLI_URL], check=True)
        checked(cli.read_bytes(), CLI_SHA)
        with zipfile.ZipFile(cli) as archive:
            archive.extractall(root / "cli")
        os.environ["PATH"] = str(root / "cli/nsh/bin") + os.pathsep + os.environ["PATH"]
        version = subprocess.check_output(["nsh", "--version"], text=True).strip()
        if "0.10.0" not in version:
            raise ValueError(version)
        print(version, flush=True)
        data = checked((Path(os.environ["RUNNER_TEMP"]) / "native.zip").read_bytes(), ZIP_SHA)
        with zipfile.ZipFile(io.BytesIO(data)) as archive:
            inner = archive.read("dschat-native-windows-x64.tar.gz")
        with tarfile.open(fileobj=io.BytesIO(inner), mode="r:gz") as archive:
            archive.extractall(root / "host", filter="data")
        runtime = root / "host/runtime"
        host = runtime / "windows/nsh-windows-host.exe"
        checked(host.read_bytes(), HOST_SHA)
        description = json.loads(subprocess.check_output([host, "--describe-custom-nsh"]))
        if not any("class WasmInstance" in m["declarations"] for m in description["sets"]):
            raise ValueError("Missing WasmInstance in Windows Native")
        os.environ["NSH_RUNTIME"] = str(runtime)
        subprocess.run([sys.executable, "ci/smoke_wasm.py", "windows", "--runtime", runtime], check=True)
        app = root / "probe"
        prepare(app)
        subprocess.run(["nsh", "check"], cwd=app, check=True, timeout=90)
        subprocess.run(["nsh", "test", "Probe.test.tsx", "--target", "windows", "--release", "-v"],
                       cwd=app, check=True, timeout=90)


APP = """
import { mount, nativeModule, signal, Text, View } from "nsh";
import { instantiateWasm } from "@yuyi919/nsh-host/wasm";
import {refs,mb,gc} from "./data";
const status = signal("waiting");
const results = signal("");
const text = "报价 + 2 * (数量 - 3)";
const name = (name:string)=>({kind:"Name",name});
const num = (value:number)=>({kind:"Number",value});
const bin = (op:string,left:unknown,right:unknown)=>({kind:"Binary",op,left,right});
const cases: [string,unknown][]=[
 [text,bin("+",name("报价"),bin("*",num(2),bin("-",name("数量"),num(3))))],
 ["1+2*3",bin("+",num(1),bin("*",num(2),num(3)))],
 ["(1+2)*3",bin("*",bin("+",num(1),num(2)),num(3))],
 ["10-4-3",bin("-",bin("-",num(10),num(4)),num(3))],
 ["🍎 + 7",bin("+",name("🍎"),num(7))],
 ["1 + )",{kind:"Error",offset:4}],
 ["",{kind:"Error",offset:0}],
 ["(x + 1",{kind:"Error",offset:6}],
 ["x".repeat(2048),name("x".repeat(2048))],
];
async function ast(bytes:Uint8Array){
 const vm=await instantiateWasm(bytes,nativeModule);
 try{
 const input=vm.call("prepare")!;
 const encoder=new TextEncoder(), decoder=new TextDecoder();
 let count=0;
 for(let i=0;i<30;i++)for(const [src,expected] of cases){
   const data=encoder.encode(src);
   vm.write(input,data);
   const n=vm.call("parse",data.length)!;
   if(n<0)throw Error("bad length "+n);
   const actual=JSON.parse(decoder.decode(vm.read(131072,n)));
   if(JSON.stringify(actual)!==JSON.stringify(expected))throw Error("mismatch #"+count+" "+JSON.stringify(actual).slice(0,160));
   count++;
 }
 return "PASS "+count;
 }finally{vm.dispose()}
}
async function run() {
  if ((globalThis as { WebAssembly?: unknown }).WebAssembly) throw Error("Expected native bridge");
  const plain = await ast(mb);
  const managed = await ast(gc);
  const vm = await instantiateWasm(refs, nativeModule);
  try {
    for (const [fn, msg] of [["refOut", "result"], ["spin", "fuel"]]) {
      try {
        vm.call(fn);
      } catch (error) {
        if (!String(error).includes(msg)) throw error;
        continue;
      }
      throw Error("Expected rejection of " + fn);
    }
    if (vm.call("compute", 42) !== 42) throw Error("Failed call_ref after fuel trap");
  } finally {
    vm.dispose();
  }
  return "wasm " + plain + " | wasm-gc " + managed + " | refs and fuel PASS";
}
run().then(s => results.set(s), e => results.set(String(e))).finally(() => status.set("Finished"));
mount(() => <View><Text>{results()}</Text><Text>{status()}</Text></View>);
"""

PROBE = """
import { open, test } from "nsh/test";
test("Wasmtime native GC and numeric ABI", async () => {
  const app = await open("./App.tsx");
  await app.waitFor("Finished", { timeout: 30000 });
  const result = app.texts();
  console.log(result);
  if (!result.includes("wasm PASS 270 | wasm-gc PASS 270 | refs and fuel PASS")) {
    throw new Error(JSON.stringify(result));
  }
});
"""


if __name__ == "__main__":
    main()
