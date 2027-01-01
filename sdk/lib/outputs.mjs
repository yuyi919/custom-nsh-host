import { existsSync, lstatSync, mkdirSync, mkdtempSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { execute } from "./launcher.mjs";

function webRoot(dir) {
  const files = readdirSync(dir, { withFileTypes: true }).filter(f => f.isFile()).map(f => f.name);
  return files.includes("index.html") && [/^nsh\..+\.wasm$/, /^nsh\..+\.js$/, /^app\..+\.js$/]
    .every(pattern => files.some(f => pattern.test(f)));
}

// "web" and "bytecode" are verified convenience commands. Normal build and
// package invocations go straight to NSH, including any custom output layout.
export async function buildOutput(launch, name, noJekyll = false) {
  const web = name === "web";
  const dir = join(launch.root, ".nsh", "out");
  const destination = web ? join(launch.root, "dist") : join(dir, "ci-bundle");
  if (web) {
    const check = await execute(launch, ["check"]);
    if (check) return check;
  }
  mkdirSync(dir, { recursive: true });
  const stage = mkdtempSync(join(dir, name + "-"));
  try {
    const out = join(stage, "build");
    const args = web ? ["package", "--target", "web"] : ["build", "--release"];
    const code = await execute(launch, [...args, "-o", out]);
    if (code) return code;
    let result = out;
    if (web) {
      const children = readdirSync(out, { withFileTypes: true }).filter(f => f.isDirectory());
      const sites = [out, ...children.map(f => join(out, f.name))].filter(webRoot);
      if (sites.length !== 1) throw Error("Expected one NSH Web package with index.html, Wasm and JS.");
      result = sites[0];
      if (noJekyll) writeFileSync(join(result, ".nojekyll"), "");
    } else if (!statSync(join(out, "bundle.nshc"), { throwIfNoEntry: false })?.size) {
      throw Error("Missing NSH bytecode bundle.nshc");
    }
    const old = join(stage, "previous");
    const existing = lstatSync(destination, { throwIfNoEntry: false });
    if (existing) {
      if (!existing.isDirectory() || (readdirSync(destination).length &&
          !(web ? webRoot(destination) : existsSync(join(destination, "bundle.nshc")))))
        throw Error("Refusing to replace unrelated output at " + destination);
      renameSync(destination, old);
    }
    try {
      renameSync(result, destination);
    } catch (error) {
      if (existing) renameSync(old, destination);
      throw error;
    }
    console.error("Verified NSH " + name + " in " + destination);
    return 0;
  } finally {
    rmSync(stage, { recursive: true, force: true, maxRetries: 3 });
  }
}
