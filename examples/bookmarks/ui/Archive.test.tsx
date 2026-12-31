import { expect, open, test } from "nsh/test";
import { fixtureUrl } from "./src/fixture";

test("archive a local page via the real sidecar", async () => {
  const app = await open("./App.tsx", { width: 1160, height: 790, network: "live" });
  await app.waitUntil(() => app.texts().includes("归档网页") || app.texts().join(" ").includes("failed"), {timeout: 5000});
  if (!app.texts().includes("归档网页")) throw Error(app.texts().join(" | "));
  await app.type("id:url", fixtureUrl);
  await app.type("id:slug", "dev/rust/lmdb, design/ui");
  await app.press("id:save");
  await app.waitFor("id:saved", { timeout: 30000 });
  expect(app.texts().join(" ")).toContain("Page bottom");
}, 50000);
