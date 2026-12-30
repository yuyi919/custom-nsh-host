// No top-level imports: Web can load this entry without NSH or a native registry.
const MAX_BYTES = 8 * 1024 * 1024;

function checkedBytes(bytes) {
  if (!(bytes instanceof Uint8Array)) throw new TypeError("Expected Uint8Array");
  if (bytes.byteLength > MAX_BYTES) throw new RangeError("Wasm transfer exceeds 8 MiB");
}

function range(value, max) {
  if (!Number.isInteger(value) || value < 0 || value > max) {
    throw new RangeError("Invalid Wasm memory range");
  }
}

async function browserInstance(bytes, wasm) {
  const module = await wasm.compile(bytes);
  if (wasm.Module.imports(module).length) throw new Error("Wasm imports are not supported");
  const { exports } = await wasm.instantiate(module);
  function view(offset, length) {
    if (!(exports.memory instanceof wasm.Memory)) throw new Error("Missing memory export");
    // A call to memory.grow can invalidate all previous views.
    return new Uint8Array(exports.memory.buffer, offset, length);
  }
  return {
    invoke(name, args) {
      const fn = exports[name];
      if (typeof fn !== "function") throw new Error("Missing function export");
      if (fn.length !== args.length) throw new TypeError("Wrong argument count");
      return fn(...args);
    },
    read: (offset, length) => view(offset, length).slice(),
    write: (offset, data) => view(offset, data.length).set(data),
  };
}

export async function instantiateWasm(bytes, nativeModule) {
  checkedBytes(bytes);
  const wasm = globalThis.WebAssembly;
  let instance;
  if (wasm) {
    instance = await browserInstance(bytes, wasm);
  } else {
    const Native = nativeModule?.("baldron-nsh-native")?.WasmInstance;
    if (!Native) throw new Error("Wasm requires WebAssembly or a host providing WasmInstance");
    // A failed async compile must never trigger a second, blocking compile.
    instance = typeof Native.instantiate === "function" ? await Native.instantiate(bytes) : new Native(bytes);
  }
  function live() {
    if (!instance) throw new Error("Wasm instance disposed");
    return instance;
  }
  return {
    call(name, ...args) {
      if (typeof name !== "string" || args.some(value => typeof value !== "number")) {
        throw new TypeError("Expected a Wasm export name and numeric arguments");
      }
      const value = live().invoke(name, args);
      if (value == null) return undefined;
      if (typeof value !== "number") throw new TypeError("Unsupported Wasm result");
      return value;
    },
    read(offset, length) {
      range(offset, 0xffffffff);
      range(length, MAX_BYTES);
      return live().read(offset, length);
    },
    write(offset, data) {
      range(offset, 0xffffffff);
      checkedBytes(data);
      live().write(offset, data);
    },
    dispose() {
      instance?.dispose?.();
      instance = undefined;
    },
  };
}
