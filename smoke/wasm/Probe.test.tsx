import { open, test } from "nsh/test";

test("Wasm writes, invokes and reads back through the SDK", async () => {
  const app = await open("./App.tsx");
  await app.waitFor("Wasm result 41 42 42");
});
