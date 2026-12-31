import assert from "node:assert/strict";
import test from "node:test";
import { mkdtempSync, mkdirSync, writeFileSync, readFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { installBindings } from "../lib/bindings.mjs";
import { openCatalog, readCatalog, requireCatalog } from "../lib/catalog.mjs";

test("catalog helpers require a matching native registry and keep generated declarations", async t => {
  const dir = mkdtempSync(join(tmpdir(), "native-catalog-"));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const registry = { specifier: "baldron-nsh-native", exports: [{name:"LocalCatalog"}],
    declarations: "export declare class LocalCatalog {\n  static open(namespace: string, idleSeconds: number): Promise<LocalCatalog>;\n" +
      ["setSdr", "recall", "importFromTool", "transformWithTool", "links", "recommend", "resetIndex"]
        .map(method => "  " + method + "(): Promise<void>;").join("\n") + "\n}" };
  const manifest = { sets:[registry] };
  assert.throws(() => requireCatalog({sets:[]}), /LocalCatalog/);
  assert.throws(() => requireCatalog({sets:[{...registry, declarations:""}]}), /LocalCatalog/);
  requireCatalog(manifest);
  mkdirSync(join(dir, "icons"));
  writeFileSync(join(dir, "icons/lucide.ts"), "");
  writeFileSync(join(dir, "native-modules.json"), JSON.stringify(manifest));
  installBindings(dir, dir);
  const entry = join(dir, "node_modules/baldron-nsh-native");
  assert.match(readFileSync(join(entry, "index.js"), "utf8"), /LocalCatalog.*nativeModule\("baldron-nsh-native"\)/);
  assert.ok(readFileSync(join(entry, "index.d.ts"), "utf8").includes(registry.declarations));
  await assert.rejects(openCatalog(undefined, "one"), /LocalCatalog/);
  assert.deepEqual(await openCatalog({open:(...args) => args}, "one"), ["one", 0]);
});

test("catalog traversal restarts across concurrent edits and rejects broken cursors", async () => {
  let rev = 0;
  const db = { list(before, limit) {
    assert.equal(limit, 100);
    if (!before) return { rev: ++rev, items: Array.from({length:100},(_, i) => ({id:102-i})) };
    assert.equal(before, 3);
    return {rev:2,items:[{id:2},{id:1}]};
  }};
  const result = await readCatalog(db);
  assert.equal(result.rev, 2);
  assert.equal(result.items.length, 102);
  assert.equal(result.items.at(-1).id, 1);
  await assert.rejects(readCatalog({list:() => ({rev:1, items:Array(100).fill({id:1})})}),/cursor/);
  await assert.rejects(readCatalog({list:() => ({rev:++rev, items:Array(100).fill({id:1})})}),/changed/);
});
