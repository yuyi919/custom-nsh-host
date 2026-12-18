import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { appendFileSync, mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { installBindings } from "./bindings.mjs";
import { plan, platform } from "./runtime.mjs";

export function installArchive(layout, download = fetchArchive) {
  const { asset, dir, ready } = layout;
  if (ready()) return;
  const parent = dirname(dir);
  mkdirSync(parent, { recursive: true });
  const tmp = mkdtempSync(join(parent, "stage-"));
  try {
    const file = join(tmp, "archive.tgz");
    download(asset.url, file);
    if (createHash("sha256").update(readFileSync(file)).digest("hex") !== asset.sha256)
      throw Error("Native archive checksum mismatch");
    execFileSync("tar", ["-xzf", "archive.tgz", "--strip-components=1"], { cwd: tmp });
    rmSync(file);
    if (
      !ready(tmp) ||
      JSON.parse(readFileSync(join(tmp, "package.json"), "utf8")).name !==
        "@yuyi919/nsh-host-native-" + platform
    )
      throw Error("Wrong or incomplete Native package for " + platform);
    try {
      renameSync(tmp, dir);
    } catch (error) {
      if (!ready()) throw error;
    }
  } finally {
    rmSync(tmp, { force: true, recursive: true });
  }
}

function fetchArchive(url, file) {
  console.log("Downloading NSH Native for", platform);
  execFileSync(
    "curl",
    ["-qfsSL", "--proto", "=https", "--retry", "2", "--max-time", "120", "-o", file, url],
    { stdio: "inherit" },
  );
}

export function setup() {
  const layout = plan();
  if (!layout) {
    console.log("NSH: using configured or official CLI and runtime");
    return;
  }
  if (!layout.local) {
    installArchive(layout);
    installBindings(layout.dir);
  }
  const env = layout.environment();
  console.log(
    "NSH host ready:",
    layout.local || JSON.parse(readFileSync(join(layout.dir, "package.json"), "utf8")).version,
    layout.target,
    layout.backend,
    "CLI:",
    env.NSH_BIN || "system",
  );
  if (process.env.GITHUB_ENV) {
    for (const [key, value] of Object.entries(env))
      appendFileSync(process.env.GITHUB_ENV, key + "=" + value + "\n");
    if (env.NSH_BIN && process.env.GITHUB_PATH)
      appendFileSync(process.env.GITHUB_PATH, dirname(env.NSH_BIN) + "\n");
  }
}
