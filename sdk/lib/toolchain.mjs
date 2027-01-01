import { execFileSync } from "node:child_process";
import { readFileSync, statSync } from "node:fs";
import { join } from "node:path";
import { system } from "./runtime.mjs";
import { installVerified } from "./setup.mjs";

const pins = JSON.parse(readFileSync(new URL("./toolchains.json", import.meta.url), "utf8"));
export const current = pins.current;
export const ext = process.platform === "win32" ? ".exe" : "";
const cpu = { x64: "x86_64", arm64: "arm64" }[process.arch];

export function checkVersions(host, cli) {
  if (!Object.hasOwn(pins.releases, host))
    throw Error("Unsupported NSH host " + host + ". Select a compatible SDK.");
  if (cli !== undefined && (/^nsh (\S+)/.exec(cli)?.[1] !== host || /\bnightly\b/.test(cli)))
    throw Error("Expected NSH CLI " + host + " for this host, got " + cli + ". Check NSH_BIN.");
}

// Keep the compiler, Web and GPUI in independent trees. A component must never
// mutate a CLI used by another invocation or leak into the selected Native host.
export function toolchain(cache, version, kind, download) {
  checkVersions(version);
  const suffix = system + "-" + cpu;
  const assets = {
    cli: ["nsh-" + suffix + (ext ? ".zip" : ".tar.gz"), "bin/nsh" + ext],
    web: ["nsh-web.tar.gz", "runtime/web/nsh-browser.wasm", "runtime/web/nsh.js"],
    gpui: ["nsh-gpui-" + suffix + ".tar.gz", "runtime/gpui/nsh-gpui-host" + ext],
  };
  const [name, ...files] = assets[kind];
  const sha256 = pins.releases[version][name];
  if (!sha256) throw Error("No verified NSH " + version + " release for " + name + ". Set NSH_BIN.");
  const url = "https://github.com/longbridge/nsh/releases/download/v" + version + "/" + name;
  const dir = join(cache, sha256);
  const ready = (root = dir) => files.every(file =>
    statSync(join(root, "nsh", file), { throwIfNoEntry: false })?.size > 0);
  installVerified({ asset: { url, sha256 }, dir, ready }, tmp => {
    // Windows ships bsdtar, which handles the upstream CLI zip as well.
    execFileSync("tar", [name.endsWith(".zip") ? "-xf" : "-xzf", "archive"], {
      cwd: tmp, windowsHide: true,
    });
  }, download);
  return join(dir, "nsh");
}
