import { execFileSync, spawn } from "node:child_process";
import { once } from "node:events";
import { existsSync, readFileSync } from "node:fs";
import { delimiter, dirname, isAbsolute, join, resolve } from "node:path";
import { installBindings } from "./bindings.mjs";
import { fromCI } from "./ci.mjs";
import { plan, system } from "./runtime.mjs";
import { installArchive } from "./setup.mjs";
import { checkVersions, current, ext, toolchain } from "./toolchain.mjs";

export { current as nshVersion };
export const platform = system + "-" + process.arch;
const json = file => JSON.parse(readFileSync(file, "utf8"));
const command = (launch, exe, args) => launch.supervisor
  ? [launch.supervisor, [String(process.pid), exe, ...args]] : [exe, args];

export function invoke(launch, args, { exe = launch.cli, cwd = launch.root, ...opts } = {}) {
  return execFileSync(...command(launch, exe, args), {
    env: launch.env, cwd, windowsHide: true, encoding: "utf8", maxBuffer: 8 << 20, timeout: 30000, ...opts,
  });
}

export async function execute(launch, args, { cwd = launch.root } = {}) {
  const child = spawn(...command(launch, launch.cli, args), {
    cwd, env: launch.env, windowsHide: true, stdio: "inherit",
  });
  const interrupt = () => child.kill("SIGINT");
  const terminate = () => child.kill("SIGTERM");
  process.once("SIGINT", interrupt);
  process.once("SIGTERM", terminate);
  try {
    const [code, signal] = await once(child, "exit");
    return code ?? (signal === "SIGINT" ? 130 : 143);
  } finally {
    process.off("SIGINT", interrupt);
    process.off("SIGTERM", terminate);
  }
}

export function verifyHost(launch) {
  if (!launch.manifest) throw Error("A Native host with native-modules.json is required.");
  const actual = JSON.parse(invoke(launch, ["--describe-custom-nsh"], { exe: launch.binary }));
  if (actual.nsh !== launch.manifest.nsh ||
      JSON.stringify(actual.sets) !== JSON.stringify(launch.manifest.sets))
    throw Error("The selected executable and native-modules.json do not match.");
  return actual;
}

// Callers can stage an app in a different directory after preparation. Keep all
// tool and runtime paths absolute, and all environment changes child-local.
export function prepare({
  root = process.cwd(), env = process.env, backend = env.NSH_BACKEND || "native",
  requireHost = env.NSH_REQUIRE_HOST === "1", ci, platforms, artifactCache,
  bindings = true, verify = false, download, cache,
} = {}) {
  root = resolve(root);
  env = { ...env, NSH_BACKEND: backend };
  delete env.NSH_HOST_TOKEN;
  if (!["native", "cli", "gpui", "web"].includes(backend)) throw Error("Unknown backend " + backend);
  cache ??= join(root, "node_modules", ".cache", "nsh-host");
  const tools = resolve(env.NSH_TOOLCHAIN_CACHE || join(cache, "toolchain"));
  let source = "official";
  if (ci !== undefined) {
    if (env.NSH_HOST_DIR || backend !== "native") throw Error("--ci requires Native without NSH_HOST_DIR.");
    const host = fromCI(artifactCache || join(cache, "ci"), platform, ci);
    env.NSH_HOST_DIR = host.dir;
    source = host.label;
    requireHost = true;
  }
  // NSH_BIN on its own is the explicit official escape hatch. A strict
  // Native request can pair an explicit compiler with a custom runtime.
  const selection = requireHost ? { ...env, NSH_BIN: "", NSH_USE_PREBUILT: "1" } : env;
  const layout = backend !== "web" && existsSync(join(root, "nsh.json"))
    ? plan(root, selection, platforms, cache) : null;
  if (requireHost && (layout?.backend !== "native" || backend !== "native"))
    throw Error("A custom Native host is required. Check the platform, nsh.json, nsh.lock and backend.");
  let manifest, supervisor, binary;
  if (layout) {
    if (!layout.local) {
      installArchive(layout, download);
      source = "SDK " + json(join(layout.dir, "package.json")).version;
    } else if (ci === undefined) source = "local";
    Object.assign(env, layout.environment());
    if (backend === "native") {
      manifest = json(join(layout.dir, "native-modules.json"));
      binary = join(env.NSH_RUNTIME, system, "nsh-" + system + "-host" + ext);
      if (ext) {
        const tool = join(layout.dir, "tools", "nsh-launch.exe");
        if (existsSync(tool)) supervisor = tool;
        else if (manifest.nsh === current) throw Error("Missing Windows supervisor: " + tool);
      }
    }
  }
  const version = manifest ? manifest.nsh : current;
  checkVersions(version);
  let cli = env.NSH_BIN;
  if (!cli) {
    env.NSH_INSTALL_DIR = toolchain(tools, version, "cli", download);
    cli = join(env.NSH_INSTALL_DIR, "bin", "nsh" + ext);
  } else if (/[\\/]/.test(cli)) cli = resolve(cli);
  env.NSH_BIN = cli;
  if (!layout && (backend === "web" || backend === "gpui")) {
    env.NSH_RUNTIME = join(toolchain(tools, version, backend, download), "runtime");
  } else if (!layout && backend === "cli") {
    delete env.NSH_RUNTIME;
  }
  // Resolve application tools against the project root, even for a staged
  // application in a different cwd. Avoid shell interpolation and PATH edits
  // in consumers, notably on Windows where the key is usually "Path".
  const pathKey = Object.keys(env).find(k => k.toLowerCase() === "path") || "PATH";
  const paths = [];
  if (env.NSH_HOST_PREPEND_PATH) paths.push(resolve(root, env.NSH_HOST_PREPEND_PATH));
  if (isAbsolute(cli)) paths.push(dirname(cli));
  if (paths.length) env[pathKey] = [...paths, env[pathKey]].filter(Boolean).join(delimiter);
  const launch = { root, cli, env, backend, source, version, supervisor, binary, manifest, dir: layout?.dir };
  checkVersions(version, invoke(launch, ["--version"]).trim());
  if (verify) verifyHost(launch);
  if (bindings && manifest) installBindings(layout.dir, root);
  return launch;
}

export function describe({ cli, env, backend, source, version, supervisor, binary, manifest, dir }) {
  return { cli, backend, source, version, platform, runtime: env.NSH_RUNTIME, supervisor, binary, dir,
    modules: manifest?.sets.map(({specifier, exports}) => ({specifier, exports: exports.map(e => e.name)})) };
}
