import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";

export const system = { win32: "windows", darwin: "macos", linux: "linux" }[process.platform];
export const platform = process.platform + "-" + process.arch;
const json = (path) => JSON.parse(readFileSync(path, "utf8"));

export function requiresLocalHost(app, lock, os = system) {
  if (app.rust || app.root) return true;
  const packages = new Map((lock?.packages ?? []).map((p) => [p.name, p]));
  const visited = new Set();
  function needsRust(name) {
    if (visited.has(name)) return false;
    visited.add(name);
    const pkg = packages.get(name);
    return !pkg || !!pkg.module || !!pkg.dependencies?.some(needsRust);
  }
  return Object.entries(app.dependencies ?? {}).some(
    ([name, dep]) => (!dep.targets || dep.targets.includes(os)) && needsRust(name),
  );
}

// setup and the app command can run in separate processes. Keep selection read-only.
export function plan(root = process.cwd(), env = process.env, platforms,
  cache = join(root, "node_modules", ".cache", "nsh-host")) {
  const backend = env.NSH_BACKEND || "native";
  if (env.NSH_BIN || backend === "cli") return null;
  if (!["native", "gpui"].includes(backend)) throw Error("Expected native, gpui or cli");
  const local = env.NSH_HOST_DIR && resolve(root, env.NSH_HOST_DIR);
  if (!local && (backend !== "native" || (env.CI && env.NSH_USE_PREBUILT !== "1"))) return null;
  const lock = join(root, "nsh.lock");
  if (requiresLocalHost(json(join(root, "nsh.json")), existsSync(lock) ? json(lock) : null))
    return null;
  const asset = local
    ? null
    : (platforms ?? json(new URL("../package.json", import.meta.url)).nshPlatforms)[platform];
  if (!local && !asset) return null;
  if (asset && !/^[a-f0-9]{64}$/.test(asset.sha256)) throw Error("Missing host checksum");
  const dir = local || join(cache, asset.sha256);
  const runtime = backend === "gpui" ? backend : system;
  const ext = process.platform === "win32" ? ".exe" : "";
  const cli = join(dir, "bin", "nsh" + ext);
  const executable = join("runtime", runtime, "nsh-" + runtime + "-host" + ext);
  const ready = (base = dir) =>
    existsSync(join(base, executable)) &&
    (local ? backend === "native" || existsSync(cli) :
      existsSync(join(base, "package.json")) && existsSync(join(base, "icons", "lucide.ts")));
  if (local && !ready()) throw Error("Incomplete NSH_HOST_DIR: " + local);
  function environment() {
    const vars = { NSH_RUNTIME: join(dir, "runtime") };
    if (local && existsSync(cli)) Object.assign(vars, { NSH_BIN: cli, NSH_INSTALL_DIR: dir });
    return vars;
  }
  return { local, dir, asset, ready, environment, backend, target: system + "-" + process.arch };
}

export function selectHost() {
  const layout = plan();
  return layout?.ready() ? layout : null;
}
