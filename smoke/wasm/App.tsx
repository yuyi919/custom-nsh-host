import { mount, nativeModule, signal, Text } from "nsh";
import { instantiateWasm } from "@yuyi919/nsh-host/wasm";
import { counter } from "./fixture";

const status = signal("waiting");

async function run() {
  const vm = await instantiateWasm(counter, nativeModule);
  try {
    vm.write(7, new Uint8Array([40]));
    const before = vm.read(7, 1);
    const first = vm.call("inc", 7);
    const second = vm.call("inc", 7);
    const after = vm.read(7, 1);
    if (before[0] !== 40 || first !== 41 || second !== 42 || after[0] !== 42) {
      throw new Error("Unexpected counter result or aliased memory");
    }
  } finally {
    vm.dispose();
  }
  status.set("Wasm result 41 42 42");
}

run().catch((err) => {
  status.set(String(err));
  console.error(String(err));
});
mount(() => <Text>{status()}</Text>);
