import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";
import { mkdirSync, mkdtempSync, readFileSync, renameSync, rmSync } from "node:fs";
import { dirname, join } from "node:path";
import { platform } from "./runtime.mjs";

// Only immutable, SDK-pinned URLs reach curl. Keep logs off the command's stdout
// (nsh --json, test reporters and doctor are used by other programs).
export function fetchArchive(url, file) {
  console.error("Downloading", new URL(url).pathname.split("/").at(-1));
  execFileSync("curl", ["-qfsSL", "--proto", "=https", "--retry", "2", "--max-time", "240",
    "-o", file, url], { stdio: "inherit", windowsHide: true });
}

// Publish only a complete tree. Simultaneous commands can share a cache without
// observing a partial extraction or writing into the running installation.
export function installVerified({ asset, dir, ready }, extract, download = fetchArchive) {
  if (ready()) return;
  const parent = dirname(dir);
  mkdirSync(parent, { recursive: true });
  const tmp = mkdtempSync(join(parent, "stage-"));
  try {
    const file = join(tmp, "archive");
    download(asset.url, file);
    if (createHash("sha256").update(readFileSync(file)).digest("hex") !== asset.sha256)
      throw Error("NSH archive checksum mismatch");
    extract(tmp);
    rmSync(file);
    if (!ready(tmp)) throw Error("Incomplete NSH archive for " + platform);
    try {
      renameSync(tmp, dir);
    } catch (error) {
      if (!ready()) throw Error("Cannot install NSH cache entry " + dir + ": " + error.message);
    }
  } finally {
    rmSync(tmp, { force: true, recursive: true });
  }
}

export function installArchive(layout, download) {
  installVerified(layout, tmp => {
    execFileSync("tar", ["-xzf", "archive", "--strip-components=1"], { cwd: tmp, windowsHide: true });
    if (JSON.parse(readFileSync(join(tmp, "package.json"), "utf8")).name !==
        "@yuyi919/nsh-host-native-" + platform)
      throw Error("Wrong Native package for " + platform);
  }, download);
}
