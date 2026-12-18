import test from "node:test";
import assert from "node:assert/strict";
import { mkdirSync, mkdtempSync, writeFileSync, readFileSync, rmSync, existsSync } from "node:fs";
import { join } from "node:path";
import { tmpdir } from "node:os";
import { installBindings } from "../lib/bindings.mjs";
import { plan, requiresLocalHost } from "../lib/runtime.mjs";
import { installArchive } from "../lib/setup.mjs";

function fixture(t) {
  const dir = mkdtempSync(join(tmpdir(), "nsh sdk "));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  writeFileSync(join(dir, "nsh.json"), "{}");
  return dir;
}

test("setup respects local Rust, CLI and GPUI selection", (t) => {
  const root = fixture(t);
  for (const env of [
    { NSH_BIN: "explicit" },
    { NSH_BACKEND: "cli" },
    { NSH_BACKEND: "gpui" },
    { CI: "true" },
  ])
    assert.equal(plan(root, env), null);
  assert.equal(requiresLocalHost({ rust: "native" }), true);
  assert.equal(
    requiresLocalHost(
      { dependencies: { ui: "1" } },
      {
        packages: [
          { name: "ui", dependencies: ["icons"] },
          { name: "icons", module: "icons" },
        ],
      },
    ),
    true,
  );
  assert.throws(() => plan(root, { NSH_HOST_DIR: root }), /Incomplete/);
});

test("reject corrupted downloads before extraction", (t) => {
  const dir = join(fixture(t), "cache", "entry");
  assert.throws(
    () =>
      installArchive({ dir, asset: { sha256: "0".repeat(64) }, ready: () => false }, (_, path) =>
        writeFileSync(path, "oops"),
      ),
    /checksum/,
  );
  assert.equal(existsSync(dir), false);
});

test("create direct imports for new exports, preserve existing dependencies", (t) => {
  const dir = fixture(t);
  mkdirSync(join(dir, "icons"));
  writeFileSync(join(dir, "icons/lucide.ts"), 'export const Search="icon"');
  const set = {
    specifier: "test-native",
    exports: [{ name: "Example" }],
    declarations: "export declare const Example: object;",
  };
  const sync = () => {
    writeFileSync(join(dir, "native-modules.json"), JSON.stringify({ sets: [set] }));
    installBindings(dir, dir);
  };
  sync();
  set.exports.push({ name: "Added" });
  sync();
  const entry = join(dir, "node_modules/test-native/index.js");
  assert.match(readFileSync(entry, "utf8"), /Example, Added/);
  assert.match(
    readFileSync(join(dir, "node_modules/test-native/index.d.ts"), "utf8"),
    /declare const Example/,
  );
  assert.match(readFileSync(join(dir, "node_modules/nsh-icon-lucide/index.ts"), "utf8"), /Search/);
  writeFileSync(entry, "custom");
  assert.throws(sync, /Existing file/);
  assert.equal(readFileSync(entry, "utf8"), "custom");
});
