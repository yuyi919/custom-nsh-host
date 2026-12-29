import { open, test } from "nsh/test";

test("Native Wasm FFI and runtime comparison", async () => {
  const app = await open("./App.tsx");
  await app.waitFor("Finished", { timeout: 30000 });
  if (!app.texts().includes("Passed")) throw new Error(JSON.stringify(app.texts()));
});
