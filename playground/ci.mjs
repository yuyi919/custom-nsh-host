// A successful Native artifact is usable even if another platform's job failed.
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const repository = "yuyi919/custom-nsh-host";
const api = "repos/" + repository + "/actions";
const ghJSON = (...args) => JSON.parse(execFileSync("gh", args, { encoding: "utf8" }));

export function findArtifact(runs, artifacts, platform) {
  for (const run of runs) {
    const found = artifacts.find((a) => !a.expired && a.name === platform + "-native" &&
      a.workflow_run?.id === run.databaseId && a.workflow_run.head_sha === run.headSha);
    if (found) return found;
  }
  throw Error("No non-expired main Native artifact for " + platform + ". Try the release or NSH_HOST_DIR.");
}

function download(id) {
  // Keep redirect URLs out of the terminal on download errors.
  const result = spawnSync("gh", ["api", api + "/artifacts/" + id + "/zip"], { maxBuffer: 128 * 1024 * 1024 });
  if (result.status !== 0) throw Error("Cannot download artifact " + id +
    ". Check gh auth status and artifact retention, or set NSH_HOST_DIR.");
  return result.stdout;
}

export function extractHost(base, platform, artifact, fetch = download) {
  const dir = join(base, platform + "-" + artifact.id);
  if (!existsSync(dir)) {
    const data = fetch(artifact.id);
    if ("sha256:" + createHash("sha256").update(data).digest("hex") !== artifact.digest)
      throw Error("GitHub Actions artifact digest mismatch");
    mkdirSync(base, { recursive: true });
    const tmp = mkdtempSync(join(base, "download-"));
    try {
      const archive = "dschat-native-" + platform + ".tar.gz";
      writeFileSync(join(tmp, "host.zip"), data);
      if (process.platform === "win32") execFileSync("tar", ["-xf", "host.zip", archive], { cwd: tmp });
      else execFileSync("unzip", ["-q", "host.zip", archive], { cwd: tmp });
      execFileSync("tar", ["-xzf", archive], { cwd: tmp });
      rmSync(join(tmp, archive));
      rmSync(join(tmp, "host.zip"));
      renameSync(tmp, dir);
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  }
  return { dir, label: "main · " + artifact.workflow_run.head_sha.slice(0, 7) };
}

export function fromCI(base, platform) {
  // Only main pushes of the desktop workflow. Never load pull request artifacts.
  const runs = ghJSON("run", "list", "--repo", repository, "--workflow", "hosts.yml",
    "--branch", "main", "--event", "push", "--limit", "50", "--json", "databaseId,headSha");
  const { artifacts } = ghJSON("api", api + "/artifacts?name=" + platform + "-native&per_page=100");
  return extractHost(base, platform, findArtifact(runs, artifacts, platform));
}
