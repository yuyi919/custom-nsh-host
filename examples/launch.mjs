// The examples test the SDK from this checkout. They share one lockfile for
// published platform assets. CI/local builds never need npm or the release.
import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { prepare } from "../sdk/lib/launcher.mjs";

const repo = fileURLToPath(new URL("../", import.meta.url));
const playground = join(repo, "playground");
const json = file => JSON.parse(readFileSync(file, "utf8"));

function releasePlatforms() {
  const pkg = "node_modules/@yuyi919/nsh-host";
  const spec = join(playground, pkg, "package.json");
  const locked = json(join(playground, "package-lock.json")).packages[pkg];
  if (!existsSync(spec) || json(spec).version !== locked.version) {
    execSync("npm ci --ignore-scripts --no-fund --no-audit", {
      cwd: playground, stdio: "inherit", windowsHide: true,
    });
  }
  return json(spec).nshPlatforms;
}

export function example(root, ci, options = {}) {
  return prepare({
    env: process.env.NSH_HOST_DIR
      ? { ...process.env, NSH_HOST_DIR: resolve(process.env.NSH_HOST_DIR) } : process.env,
    root, ci, backend: "native", requireHost: true,
    platforms: ci === undefined && !process.env.NSH_HOST_DIR ? releasePlatforms() : undefined,
    artifactCache: join(repo, "target/playground"),
    cache: join(playground, "node_modules/.cache/nsh-host"),
    ...options,
  });
}
