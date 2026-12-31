// Development orchestrator. The official CLI compiles TSX, the selected custom
// runtime owns the application. There is no API server or storage fallback.
import { execFileSync, spawn } from "node:child_process";
import { copyFileSync, cpSync, existsSync, mkdirSync, mkdtempSync, readFileSync,
  rmSync, watch, writeFileSync } from "node:fs";
import { createServer } from "node:http";
import { once } from "node:events";
import { tmpdir } from "node:os";
import { dirname, join, resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";
import { parseArgs } from "node:util";
import { fromCI } from "../../playground/ci.mjs";
import { checkVersions } from "../../playground/versions.mjs";
import { plan } from "../../sdk/lib/runtime.mjs";
import { installBindings, installCatalogEntry } from "../../sdk/lib/bindings.mjs";
import { requireCatalog } from "../../sdk/lib/catalog.mjs";
import { stageLegacy } from "./legacy.mjs";

const root = dirname(fileURLToPath(import.meta.url));
const source = join(root, "ui");
const repo = resolve(root, "../..");
const system = { win32: "windows", linux: "linux", darwin: "macos" }[process.platform];
const platform = system + "-" + process.arch;
const windows = process.platform === "win32";
const ext = windows ? ".exe" : "";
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

function selectHost() {
  const local = process.env.NSH_HOST_DIR;
  if (values.ci && local) throw Error("Choose --ci or NSH_HOST_DIR, not both.");
  const remembered = join(cache, "host-" + platform + ".json");
  if (local) return { dir: resolve(local), label: "Local" };
  if (!values.ci && existsSync(remembered)) {
    const host = json(remembered);
    if (existsSync(join(host.dir, "native-modules.json"))) return host;
  }
  const host = fromCI(join(repo, "target/playground"), platform, values.ci === "main" ? "" : values.ci);
  requireCatalog(json(join(host.dir, "native-modules.json")));
  writeFileSync(remembered, JSON.stringify(host));
  return host;
}

function prepareTools() {
  const dir = resolve(process.env.CARGO_TARGET_DIR || cache);
  const managed = join(cache, semantic ? "clip" : "default", "folio-tool" + ext);
  const tool = reader ? null : process.env.FOLIO_TOOL ? resolve(process.env.FOLIO_TOOL) : managed;
  const launcher = windows ? join(cache, "folio-launch.exe") : null;
  const needTool = tool && !process.env.FOLIO_TOOL && (["test","setup"].includes(command) || !existsSync(managed));
  const needLauncher = launcher && (command === "setup" || !existsSync(launcher));
  if (needTool || needLauncher) {
    const args = ["build", "--locked", "--manifest-path", join(root, "Cargo.toml"), "--target-dir", dir];
    if (needTool) args.push("--bin", "folio-tool");
    if (needLauncher) args.push("--bin", "folio-launch");
    if (semantic) args.push("--features", "clip");
    execFileSync("cargo", args, { cwd: root, stdio: "inherit", windowsHide: true });
    if (needTool) {
      mkdirSync(dirname(managed), {recursive:true});
      copyFileSync(join(dir, "debug", "folio-tool" + ext), managed);
    }
    if (needLauncher) copyFileSync(join(dir, "debug", "folio-launch.exe"), launcher);
  }
  if (tool && !existsSync(tool)) throw Error("Missing FOLIO_TOOL executable.");
  return {tool, launcher};
}

function bindings(dir, dest) {
  installBindings(dir, dest);
  installCatalogEntry(dest);
}

async function run() {
  mkdirSync(cache, {recursive:true});
  const {dir,label} = selectHost();
  const manifest = json(join(dir,"native-modules.json"));
  requireCatalog(manifest);
  const layout = plan(source, {NSH_HOST_DIR:dir});
  if (!layout || layout.backend !== "native") throw Error("Folio requires a custom desktop Native build.");
  const {tool, launcher} = prepareTools();
  const env = {...process.env, ...layout.environment(), NSH_BACKEND: "native"};
  delete env.FOLIO_LEGACY_ROOT;
  delete env.FOLIO_LEGACY_RECORDS;
  if (tool) env.BALDRON_CATALOG_TOOL = tool;
  else delete env.BALDRON_CATALOG_TOOL;
  const cli = env.NSH_BIN?.includes("/") || env.NSH_BIN?.includes(sep) ? resolve(env.NSH_BIN) : env.NSH_BIN || "nsh";
  const invoke = (exe, args) => execFileSync(launcher || exe, launcher ? [exe,...args] : args,
    {env,windowsHide:true,encoding:"utf8",maxBuffer:8<<20,timeout:30000});
  const version = command === "setup" ? undefined :
    invoke(cli, ["--version"]).trim();
  checkVersions(manifest.nsh,version);
  const binary = join(env.NSH_RUNTIME,system,"nsh-" + system + "-host" + ext);
  const actual = JSON.parse(invoke(binary, ["--describe-custom-nsh"]));
  requireCatalog(actual);
  if (JSON.stringify(actual.sets) !== JSON.stringify(manifest.sets) || actual.nsh !== manifest.nsh)
    throw Error("The selected executable and native-modules.json do not match.");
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
    const child = spawn(launcher || cli, launcher ? [cli,...args] : args, {cwd:app,env,stdio:"inherit",windowsHide:true});
    const stop = () => child.kill();
    process.once("SIGINT",stop);
    process.once("SIGTERM",stop);
    const [code,signal] = await once(child,"exit");
    process.off("SIGINT",stop);
    process.off("SIGTERM",stop);
    if (code !== 0) throw Error("NSH exited with " + (code ?? signal));
  } finally {
    watcher?.close();
    fixture?.close();
    fixture?.closeAllConnections();
    rmSync(stage,{recursive:true,force:true,maxRetries:5,retryDelay:150});
  }
}

run().catch(error => {console.error(error.message);process.exitCode=1;});
