// A successful Native artifact is usable even if another platform's job failed.
import { execFileSync, spawnSync } from "node:child_process";
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, mkdtempSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const repository = "yuyi919/custom-nsh-host";
const api = "repos/" + repository + "/actions";
const ghJSON = (...args) => JSON.parse(execFileSync("gh", args, { encoding: "utf8", windowsHide: true }));

export function findArtifact(runs, artifacts, platform) {
  for (const run of runs) {
    const found = artifacts.find((a) => !a.expired && a.name === platform + "-native" &&
      a.workflow_run?.id === run.databaseId && a.workflow_run.head_sha === run.headSha);
    if (found) return found;
  }
  throw Error("No non-expired Native artifact for " + platform + ". Try the release or NSH_HOST_DIR.");
}

function download(id) {
  // Keep redirect URLs out of the terminal on download errors.
  const result = spawnSync("gh", ["api", api + "/artifacts/" + id + "/zip"], { windowsHide: true, maxBuffer: 128 * 1024 * 1024 });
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
      if (process.platform === "win32") execFileSync("tar", ["-xf", "host.zip", archive], { cwd: tmp, windowsHide: true });
      else execFileSync("unzip", ["-q", "host.zip", archive], { cwd: tmp, windowsHide: true });
      execFileSync("tar", ["-xzf", archive], { cwd: tmp, windowsHide: true });
      rmSync(join(tmp, archive));
      rmSync(join(tmp, "host.zip"));
      try {
        renameSync(tmp, dir);
      } catch (error) {
        if (!existsSync(dir)) throw error; // Another caller finished first.
      }
    } finally {
      rmSync(tmp, { recursive: true, force: true });
    }
  }
  return { dir, label: (artifact.workflow_run.head_branch || "CI") + " · " + artifact.workflow_run.head_sha.slice(0, 7) };
}

export function selectedRun(run, id) {
  if (!/^[1-9]\d*$/.test(id) || String(run.id) !== id ||
      !["push", "workflow_dispatch"].includes(run.event) ||
      run.path !== ".github/workflows/hosts.yml" ||
      run.repository?.full_name !== repository || run.head_repository?.full_name !== repository ||
      !/^[0-9a-f]{40}$/.test(run.head_sha)) {
    throw Error("Expected a trusted desktop workflow run for " + repository);
  }
  return { databaseId: run.id, headSha: run.head_sha };
}

export function fromCI(base, platform, id = "") {
  // The default only trusts main pushes. A developer can opt into an
  // explicit run from this repository. Never accept PR or fork artifacts.
  if (id && !/^[1-9]\d*$/.test(id)) throw Error("Expected a numeric --ci=RUN_ID");
  const runs = id ? [selectedRun(ghJSON("api", api + "/runs/" + id), id)] :
    ghJSON("run", "list", "--repo", repository, "--workflow", "hosts.yml",
      "--branch", "main", "--event", "push", "--limit", "50", "--json", "databaseId,headSha");
  const url = id ? "/runs/" + id + "/artifacts?per_page=100" :
    "/artifacts?name=" + platform + "-native&per_page=100";
  const { artifacts } = ghJSON("api", api + url);
  return extractHost(base, platform, findArtifact(runs, artifacts, platform));
}
