// Development orchestrator. The official CLI compiles TSX, the selected custom
// runtime owns the application. There is no API server or storage fallback.
import { execFileSync } from "node:child_process";
import { copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync,
  rmSync, watch, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { once } from "node:events";
import { tmpdir } from "node:os";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { example } from "../launch.mjs";
import { execute, platform } from "../../sdk/lib/launcher.mjs";
import { system } from "../../sdk/lib/runtime.mjs";
import { installBindings, installCatalogEntry } from "../../sdk/lib/bindings.mjs";
import { requireCatalog } from "../../sdk/lib/catalog.mjs";
import { stageLegacy } from "./legacy.mjs";

const root = dirname(fileURLToPath(import.meta.url));
const source = join(root, "ui");
const ext = process.platform === "win32" ? ".exe" : "";
const cache = join(root, "target");
const json = file => JSON.parse(readFileSync(file, "utf8"));
const { values, positionals } = parseArgs({
  allowPositionals: true,
  args: process.argv.slice(2).map(arg => arg === "--ci" ? "--ci=main" : arg),
  options: { ci: { type:"string" }, clip: { type:"boolean" }, "no-tool": { type:"boolean" },
    "import-legacy": { type:"string" }, filter: { type:"string" } },
});
const command = positionals[0] || "dev";
const semantic = !!values.clip;
const reader = !!values["no-tool"];
if (!system || !["dev","setup","check","build","test"].includes(command) || positionals.length > 1 ||
    (reader && (semantic || values["import-legacy"])) || (values.filter && command !== "test") ||
    (values["import-legacy"] && !["dev","test"].includes(command))) {
  throw Error("Usage: node examples/bookmarks [setup|dev|check|build|test] [--ci[=RUN_ID]] [--clip|--no-tool] [--import-legacy=DIR] [--filter=TEST]");
}

function prepareTools() {
  const dir = resolve(process.env.CARGO_TARGET_DIR || cache);
  const managed = join(cache, semantic ? "clip" : "default", "folio-tool" + ext);
  const tool = reader ? null : process.env.FOLIO_TOOL ? resolve(process.env.FOLIO_TOOL) : managed;
  if (tool && !process.env.FOLIO_TOOL && (["test","setup"].includes(command) || !existsSync(managed))) {
    const args = ["build", "--locked", "--manifest-path", join(root, "Cargo.toml"), "--target-dir", dir,
      "--bin", "folio-tool"];
    if (semantic) args.push("--features", "clip");
    execFileSync("cargo", args, { cwd: root, stdio: "inherit", windowsHide: true });
    mkdirSync(dirname(managed), {recursive:true});
    copyFileSync(join(dir, "debug", "folio-tool" + ext), managed);
  }
  if (tool && !existsSync(tool)) throw Error("Missing FOLIO_TOOL executable.");
  return tool;
}

function bindings(dir, dest) {
  installBindings(dir, dest);
  installCatalogEntry(dest);
}

async function run() {
  mkdirSync(cache, {recursive:true});
  const host = example(source, values.ci === "main" ? "" : values.ci, {bindings:false, verify:true});
  const { dir, source:label, env, binary, manifest } = host;
  requireCatalog(manifest);
  const tool = prepareTools();
  delete env.FOLIO_LEGACY_ROOT;
  delete env.FOLIO_LEGACY_RECORDS;
  if (tool) env.BALDRON_CATALOG_TOOL = tool;
  else delete env.BALDRON_CATALOG_TOOL;
  console.log("Folio ·", label, "·", platform, "· NSH", manifest.nsh, "· baldron-nsh-native.LocalCatalog");
  console.log("Native runtime", binary);
  if (command === "setup") {
    bindings(dir,source);
    return;
  }
  const stage = mkdtempSync(join(tmpdir(),"folio-ui-"));
  const app = join(stage,"app");
  const test = command === "test";
  let fixture, watcher;
  try {
    cpSync(source,app,{recursive:true,filter: p => ![join(source,"node_modules"),join(source,".nsh")].includes(p)});
    bindings(dir,app);
    const config = json(join(source,"nsh.json"));
    if (tool) config.capabilities.process = { execute:[tool] };
    if (test) config.id = "dev.baldron.bookmarks.test";
    writeFileSync(join(app,"nsh.json"), JSON.stringify(config,null,2));
    const ttl = Number(env.BOOKMARK_TTL_SECONDS ?? 120);
    if (!Number.isInteger(ttl) || ttl < 1 || ttl > 3600) throw Error("BOOKMARK_TTL_SECONDS must be 1–3600");
    const settings = {semantic, ttl, toolsAvailable: !!tool, fixtureUrl:"", screenshotDir:"", legacy:null};
    if (test) {
      if (process.env.BOOKMARK_TEST_SHOTS) {
        settings.screenshotDir = resolve(process.env.BOOKMARK_TEST_SHOTS);
        mkdirSync(settings.screenshotDir, { recursive:true });
      }
      if (!reader) {
        const article = readFileSync(join(root,"src/demo.html"));
        fixture = createServer((req,res) => {
          if (req.method !== "GET" || req.url !== "/") {res.writeHead(404);res.end();return;}
          res.writeHead(200, {"Content-Type":"text/html; charset=utf-8"});
          res.end(article);
        });
        fixture.listen(0,"127.0.0.1");
        await once(fixture,"listening");
        settings.fixtureUrl = "http://127.0.0.1:" + fixture.address().port + "/";
      }
    }
    if (values["import-legacy"]) {
      const {ids, library, env:legacyEnv} = await stageLegacy(values["import-legacy"], stage);
      Object.assign(env,legacyEnv);
      settings.legacy = {ids,library};
    }
    writeFileSync(join(app,"src/fixture.ts"), Object.entries(settings)
      .map(([key,value]) => "export const " + key + (key === "legacy" ? ": { library: string; ids: number[] } | null" : "") +
        " = " + JSON.stringify(value) + ";").join("\n"));
    if (command === "dev") {
      watcher = watch(source,{recursive:true},(_,file) => {
        if (!file || file.includes("..") || /(^|[\\/])(?:node_modules|\.nsh)(?:[\\/]|$)/.test(file) ||
            !/\.(tsx?|svg)$/.test(file) || file.endsWith("fixture.ts")) return;
        const input = join(source,file);
        if (existsSync(input)) {
          mkdirSync(dirname(join(app,file)), {recursive:true});
          copyFileSync(input,join(app,file));
        }
      });
    }
    const args = {dev:["dev","--target",system],test:["test","Archive.test.tsx","--target",system,"-v"],
      check:["check"], build:["build","--release","-o",join(cache,"out")]}[command];
    if (values.filter) args.push("--filter",values.filter);
    process.exitCode = await execute(host, args, {cwd:app});
  } finally {
    watcher?.close();
    fixture?.close();
    fixture?.closeAllConnections();
    rmSync(stage,{recursive:true,force:true,maxRetries:5,retryDelay:150});
  }
}

run().catch(error => {console.error(error.message);process.exitCode=1;});
