import test from "node:test";
import assert from "node:assert/strict";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { delimiter, join } from "node:path";
import { tmpdir } from "node:os";
import { spawnSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import { parseCommand } from "../lib/commands.mjs";
import { prepare, describe } from "../lib/launcher.mjs";
import { system } from "../lib/runtime.mjs";
import { current, toolchain } from "../lib/toolchain.mjs";

const posix = { skip: process.platform === "win32" && "uses test executables with a shebang" };
const bin = fileURLToPath(new URL("../bin/nsh-host.mjs", import.meta.url));

function fixture(t) {
  const root = mkdtempSync(join(tmpdir(), "nsh app "));
  t.after(() => rmSync(root, { recursive: true, force: true }));
  writeFileSync(join(root, "nsh.json"), "{}");
  return root;
}

function app(t) {
  const root = fixture(t);
  const runtime = join(root, "runtime", system);
  const cli = join(root, "fake compiler");
  const manifest = { nsh: current, sets: [{ specifier: "demo-native", exports: [{ name: "Test" }],
    declarations: "export declare const Test: unknown" }] };
  const registry = join(root, "native-modules.json");
  mkdirSync(runtime, { recursive: true });
  mkdirSync(join(root, "icons"));
  writeFileSync(join(root, "icons/lucide.ts"), "// fixture");
  writeFileSync(registry, JSON.stringify(manifest));
  writeFileSync(join(runtime, "nsh-" + system + "-host"),
    "#!/usr/bin/env node\nconsole.log(" + JSON.stringify(JSON.stringify(manifest)) + ")", { mode: 0o755 });
  writeFileSync(cli, [
    "#!/usr/bin/env node",
    "const fs = require('node:fs'); const args = process.argv.slice(2);",
    "if (args[0] === '--version') console.log('nsh ' + (process.env.FAKE_VERSION || '" + current + "'));",
    "else if (args[0] === 'build' || args[0] === 'package') {",
    "  const web = args[0] === 'package';",
    "  const out = args[args.indexOf('-o')+1] + (web ? '/nested' : '');",
    "  fs.mkdirSync(out, {recursive:true});",
    "  const files = web ? ['index.html','nsh.123.js','nsh.123.wasm','app.123.js'] : ['bundle.nshc'];",
    "  if (process.env.BROKEN) files.pop();",
    "  for (const f of files) fs.writeFileSync(out+'/'+f,'ok');",
    "} else {",
    "  console.log(JSON.stringify({args, secret: process.env.NSH_HOST_TOKEN, runtime: process.env.NSH_RUNTIME}));",
    "  process.exitCode = Number(process.env.FAKE_STATUS || 0);",
    "}",
  ].join("\n"), { mode: 0o755 });
  const env = { PATH: process.env.PATH, NSH_BIN: cli, NSH_HOST_DIR: root, NSH_HOST_TOKEN: "not-for-the-app" };
  const run = (args, overrides = {}) => spawnSync(process.execPath, [bin, ...args], {
    cwd: root, env: { ...env, ...overrides }, encoding: "utf8",
  });
  return { root, registry, run, env };
}

test("parse target and selection flags without consuming application arguments", () => {
  assert.deepEqual(parseCommand(["dev", "--", "--ci", "--target=web"], {NSH_BACKEND:"gpui"}).args,
    ["dev", "--target", "gpui", "--", "--ci", "--target=web"]);
  const parsed = parseCommand(["--ci=123", "test", "app", "--filter", "two words"], {});
  assert.equal(parsed.options.ci, "123");
  assert.deepEqual(parsed.args, ["test", "app", "--filter", "two words"]);
  assert.equal(parseCommand(["package", "--target", "web"], {}).options.backend, "web");
  assert.equal(parseCommand(["dev", "--target=gpui"], {}).options.backend, "gpui");
  for (const invalid of ["--ci=0", "--ci=", "--ci=test"])
    assert.throws(() => parseCommand(["dev", invalid], {}), /RUN_ID/);
  assert.throws(() => parseCommand(["setup", "--target"], {}), /Unexpected/);
});

test("reject corrupted official components and mismatched selections before executing them", t => {
  const root = fixture(t);
  for (const kind of ["cli", "web", "gpui"]) {
    assert.throws(() => toolchain(root, current, kind, (url, path) => {
      assert.match(url, /^https:\/\/github\.com\/longbridge\/nsh\/releases\/download\/v/);
      writeFileSync(path, "corrupt");
    }), /checksum mismatch/);
  }
  for (const backend of ["gpui", "cli", "web"])
    assert.throws(() => prepare({root, backend, env:{}, requireHost:true}), /custom Native host/);
  assert.throws(() => prepare({root, env:{NSH_HOST_DIR:root}, ci:"1"}), /requires Native/);
  writeFileSync(join(root, "nsh.json"), '{"rust":"local"}');
  assert.throws(() => prepare({root, env:{NSH_HOST_DIR:root}, requireHost:true}), /custom Native host/);
});

test("strict selection checks the binary, no environment or diagnostic noise in JSON", posix, t => {
  const { root, env, run, registry } = app(t);
  const original = env.PATH;
  env.NSH_HOST_PREPEND_PATH = "tools with spaces";
  const launch = prepare({root, env, requireHost:true, verify:true});
  assert.equal(launch.env.PATH.split(delimiter)[0], join(root, "tools with spaces"));
  assert.equal(env.PATH, original);
  assert.equal(launch.env.NSH_HOST_TOKEN, undefined);
  assert.equal(env.NSH_HOST_TOKEN, "not-for-the-app");
  assert.ok(existsSync(join(root,"node_modules/demo-native/index.d.ts")));
  const result = run(["doctor", "--json", "--require-host"]);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(JSON.parse(result.stdout), JSON.parse(JSON.stringify(describe(launch))));
  assert.match(run(["setup","--require-host"], {FAKE_VERSION:"0.0.1"}).stderr, /Expected NSH CLI/);
  writeFileSync(registry, JSON.stringify({nsh:current, sets:[]}));
  assert.throws(() => prepare({root, env, requireHost:true, verify:true}), /do not match/);
});

test("forward exact arguments, nonzero exit and explicit official fallback", posix, t => {
  const { root, run } = app(t);
  const args = ["test","app","--filter","x $HOME & spaces","--","--ci"];
  const result = run(["--require-host", ...args], { FAKE_STATUS:"37" });
  assert.equal(result.status, 37, result.stderr);
  assert.deepEqual(JSON.parse(result.stdout), {args, runtime:join(root,"runtime")});
  const fallback = run(["dev"], {NSH_BACKEND:"cli",NSH_RUNTIME:"stale"});
  assert.equal(fallback.status, 0, fallback.stderr);
  assert.deepEqual(JSON.parse(fallback.stdout), {args:["dev"]});
});

test("verify fresh bytecode and a flat Web package, preserving existing files on errors", posix, t => {
  const { root, run } = app(t);
  const pins = JSON.parse(readFileSync(new URL("../lib/toolchains.json",import.meta.url)));
  const web = join(root,pins.releases[current]["nsh-web.tar.gz"],"nsh/runtime/web");
  mkdirSync(web,{recursive:true});
  for (const f of ["nsh-browser.wasm","nsh.js"]) writeFileSync(join(web,f),"test");
  for (const [args, file] of [[["web","--no-jekyll"],"dist/index.html"],
    [["bytecode"],".nsh/out/ci-bundle/bundle.nshc"]]) {
    const opts = {NSH_TOOLCHAIN_CACHE:root};
    const build = run(args, opts);
    assert.equal(build.status, 0, build.stderr);
    assert.equal(readFileSync(join(root,file),"utf8"),"ok");
    writeFileSync(join(root,file),"previous");
    assert.equal(run(args, {...opts,BROKEN:"1"}).status, 1);
    assert.equal(readFileSync(join(root,file),"utf8"),"previous");
  }
  assert.ok(existsSync(join(root,"dist/.nojekyll")));
  rmSync(join(root,"dist/index.html"));
  assert.match(run(["web"],{NSH_TOOLCHAIN_CACHE:root}).stderr, /unrelated output/);
});
