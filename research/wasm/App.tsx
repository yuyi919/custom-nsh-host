import { mount, nativeModule, signal, Text, View } from "nsh";
import { instantiateWasm, type WasmHandle } from "@yuyi919/nsh-host/wasm";
import { xx, mb, gc } from "./data";

const text = "报价 + 2 * (数量 - 3)";
const name = (name: string) => ({ kind: "Name", name });
const num = (value: number) => ({ kind: "Number", value });
const bin = (op: string, left: unknown, right: unknown) => ({ kind: "Binary", op, left, right });
const cases: [string, unknown][] = [
  [text, bin("+", name("报价"), bin("*", num(2), bin("-", name("数量"), num(3))))],
  ["1+2*3", bin("+", num(1), bin("*", num(2), num(3)))],
  ["(1+2)*3", bin("*", bin("+", num(1), num(2)), num(3))],
  ["10-4-3", bin("-", bin("-", num(10), num(4)), num(3))],
  ["🍎 + 7", bin("+", name("🍎"), num(7))],
  ["1 + )", { kind: "Error", offset: 4 }],
  ["", { kind: "Error", offset: 0 }],
  ["(x + 1", { kind: "Error", offset: 6 }],
  ["x".repeat(2048), name("x".repeat(2048))],
];

// Milliseconds per iteration of the entire callback. Warm up before timing.
function average(n: number, run: () => void) {
  run();
  const start = performance.now();
  for (let i = 0; i < n; i++) run();
  return (performance.now() - start) / n;
}

function ast(vm: WasmHandle) {
  const ptr = vm.call("prepare");
  if (ptr !== 65536) throw Error("Unexpected input address");
  const encoder = new TextEncoder(), decoder = new TextDecoder();
  function check(source: string, expected: unknown) {
    const data = encoder.encode(source);
    vm.write(ptr!, data);
    const n = vm.call("parse", data.length)!;
    if (n <= 0 || n > 65536) throw Error("Invalid output length");
    const value = JSON.parse(decoder.decode(vm.read(131072, n)));
    if (JSON.stringify(value) !== JSON.stringify(expected)) throw Error("AST mismatch");
  }
  check(...cases[0]);
  return () => {
    const suite = average(30, () => {
      for (const item of cases) check(...item);
    });

    // Reuse the last 2048-byte input. Time only the FFI call and guest work.
    const length = vm.call("parse", 2048);
    const resident = average(60, () => {
      if (vm.call("parse", 2048) !== length) throw Error("Unstable parse length");
    });
    const last = JSON.parse(decoder.decode(vm.read(131072, length!)));
    if (last.name !== "x".repeat(2048)) throw Error("Wrong resident parse");
    return { suite, resident };
  };
}

function hash(vm: WasmHandle) {
  const ptr = vm.call("Hash_GetBuffer")!;
  function finish() {
    vm.call("Hash_Final");
    return [...vm.read(ptr, 4)].map(b => b.toString(16).padStart(2, "0")).join("");
  }
  function digest(data: Uint8Array) {
    vm.call("Hash_Init", 0);
    for (let i = 0; i < data.length; i += 4093) {
      const part = data.subarray(i, i + 4093);
      vm.write(ptr, part);
      vm.call("Hash_Update", part.length);
    }
    return finish();
  }
  const inputs = ["", "abc", text, "hello世界🌍".repeat(8192)].map(s => new TextEncoder().encode(s));
  const hashes = inputs.map(digest).join(" ");
  if (hashes !== "02cc5d05 32d153ff 8f8d8b9f e463b09f") throw Error(hashes);
  return () => {
    const large = average(60, () => {
      if (digest(inputs[3]) !== "e463b09f") throw Error("Digest mismatch");
    });
    // The 15-byte phrase repeats. Reuse 273 copies in guest memory (4095 bytes).
    // Hash_Final overwrites eight bytes (the four-byte digest and four zeros).
    vm.write(ptr, inputs[3].subarray(0, 4095));
    const prefix = inputs[3].subarray(0, 8);
    const resident = average(60, () => {
      vm.write(ptr, prefix);
      vm.call("Hash_Init", 0);
      for (let i = 0; i < 30; i++) vm.call("Hash_Update", 4095);
      vm.call("Hash_Update", 30);
      if (finish() !== "e463b09f") throw Error("Resident digest mismatch");
    });
    const scalar = average(3000, () => {
      if (vm.call("Hash_GetBuffer") !== ptr) throw Error("Unexpected pointer");
    });
    return { hashes, large, resident, scalar };
  };
}

async function measure(bytes: Uint8Array, prepare: (vm: WasmHandle) => () => object) {
  const start = performance.now();
  const vm = await instantiateWasm(bytes, nativeModule);
  const first = performance.now() - start;
  try {
    // Wasmi lazily translates functions, so measure through the first checked output as well.
    const benchmark = prepare(vm);
    const ready = performance.now() - start;
    const again: number[] = [];
    for (let i = 0; i < 5; i++) {
      const before = performance.now();
      const other = await instantiateWasm(bytes, nativeModule);
      again.push(performance.now() - before);
      other.dispose();
    }
    return { first, ready, again, ...benchmark() };
  } finally {
    vm.dispose();
  }
}

async function run() {
  if ((globalThis as { WebAssembly?: unknown }).WebAssembly) throw Error("Expected native bridge");
  // Only the ordinary MoonBit module pays for first engine initialization.
  const plain = await measure(mb, ast);
  const xxh32 = await measure(xx, hash);
  let managed;
  try {
    managed = await measure(gc, ast);
  } catch (err) {
    if (!String(err).includes("gc proposal must be enabled")) throw err;
    managed = null; // Accepted only for the Wasmi baseline by bench.py.
  }
  console.log("WASM_BENCH " + JSON.stringify({ plain, xxh32, managed }));
}

const status = signal("Running");
const done = signal("");
run().then(() => status.set("Passed"), err => status.set(String(err))).finally(() => done.set("Finished"));
mount(() => <View><Text>{status()}</Text><Text>{done()}</Text></View>);
