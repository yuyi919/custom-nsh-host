import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { instantiateWasm } from "../lib/wasm.mjs";

const bytes = new Uint8Array(readFileSync(new URL("../../native/tests/fixtures/counter.wasm", import.meta.url)));

test("Web: copied memory, persistent state, isolated instances and disposal", async () => {
  const a = await instantiateWasm(bytes, () => assert.fail("accessed native registry"));
  const b = await instantiateWasm(bytes);
  a.write(7, Uint8Array.of(40));
  const snapshot = a.read(7, 1);
  assert.equal(a.call("inc", 7), 41);
  assert.equal(a.call("inc", 7), 42);
  assert.deepEqual(snapshot, Uint8Array.of(40));
  assert.deepEqual(a.read(7, 1), Uint8Array.of(42));
  assert.deepEqual(b.read(7, 1), Uint8Array.of(0));
  assert.throws(() => a.call("missing"));
  assert.throws(() => a.call("inc"));
  assert.throws(() => a.call("inc", 65536));
  assert.throws(() => a.read(-1, 1));
  assert.throws(() => a.read(0, 8 * 1024 * 1024 + 1));
  assert.throws(() => a.write(65536, Uint8Array.of(1)));
  a.dispose();
  a.dispose();
  assert.throws(() => a.call("inc", 0), /disposed/);
  b.dispose();
  await assert.rejects(instantiateWasm(Uint8Array.of(0)));
});

test("native: prefer the async factory, propagate rejection without retrying the constructor", async () => {
  const original = globalThis.WebAssembly;
  let disposed = 0;
  let constructed = 0;
  class WasmInstance {
    constructor() { constructed++; }
    static async instantiate(data) {
      assert.equal(this, WasmInstance);
      if (data !== bytes) throw Error("compile failed");
      return { invoke: () => 42, dispose: () => disposed++ };
    }
  }
  try {
    globalThis.WebAssembly = undefined;
    const native = () => ({ WasmInstance });
    const handle = await instantiateWasm(bytes, native);
    assert.equal(handle.call("inc", 41), 42);
    handle.dispose();
    handle.dispose();
    assert.equal(disposed, 1);
    await assert.rejects(instantiateWasm(Uint8Array.of(0), native), /compile failed/);
    assert.equal(constructed, 0);
  } finally {
    globalThis.WebAssembly = original;
  }
});

test("legacy native: use the registered class and dispose once", async () => {
  const original = globalThis.WebAssembly;
  let disposed = 0;
  try {
    globalThis.WebAssembly = undefined;
    await assert.rejects(instantiateWasm(bytes), /WasmInstance/);
    const handle = await instantiateWasm(bytes, name => {
      assert.equal(name, "baldron-nsh-native");
      return { WasmInstance: class {
        constructor(data) { assert.equal(data, bytes); }
        invoke(key, args) { assert.equal(key, "inc"); return args[0]+1; }
        dispose() { disposed++; }
      }};
    });
    assert.equal(handle.call("inc", 41), 42);
    handle.dispose();
    handle.dispose();
    assert.equal(disposed, 1);
  } finally {
    globalThis.WebAssembly = original;
  }
});
