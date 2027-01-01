import assert from "node:assert/strict";
import { existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import test from "node:test";
import { extractHost, findArtifact, selectedRun } from "../sdk/lib/ci.mjs";
import { checkVersions } from "../sdk/lib/toolchain.mjs";

const main = [
  { databaseId: 13, headSha: "new" },
  { databaseId: 12, headSha: "published" },
  { databaseId: 11, headSha: "old" },
];
const linux = {
  id: 1234, name: "linux-x64-native", expired: false,
  workflow_run: { id: 12, head_sha: "published" },
};

test("uses the newest available Native job for this platform, even during another build", () => {
  const artifacts = [
    { ...linux, workflow_run: { id: 11, head_sha: "old" } },
    { ...linux, name: "windows-x64-native", workflow_run: { id: 13, head_sha: "new" } },
    linux,
  ];
  assert.equal(findArtifact(main, artifacts, "linux-x64"), linux);
  assert.equal(findArtifact(main, artifacts, "windows-x64"), artifacts[1]);
});

test("requires the trusted main push's run and commit, target, and an active artifact", () => {
  const artifacts = [
    { ...linux, expired: true },
    { ...linux, name: "linux-x64-gpui" },
    { ...linux, workflow_run: { id: 14, head_sha: "published" } },
    { ...linux, workflow_run: { id: 12, head_sha: "unrelated" } },
    { ...linux, workflow_run: null },
  ];
  assert.throws(() => findArtifact(main, artifacts, "linux-x64"), /No non-expired/);
});

test("rejects a corrupt download before extracting or caching anything", (t) => {
  const dir = mkdtempSync(join(tmpdir(), "playground-"));
  t.after(() => rmSync(dir, { force: true, recursive: true }));
  const artifact = { ...linux, digest: "sha256:" + "0".repeat(64) };
  assert.throws(() => extractHost(dir, "linux-x64", artifact, () => Buffer.from("bad")), /digest mismatch/);
  assert.equal(existsSync(join(dir, "linux-x64-1234")), false);
});

test("an explicit run must belong to this repository and workflow", () => {
  const repository = { full_name: "yuyi919/custom-nsh-host" };
  const run = { id: 12, path: ".github/workflows/hosts.yml", repository, head_repository: repository,
    event: "workflow_dispatch", head_sha: "a".repeat(40) };
  assert.deepEqual(selectedRun(run, "12"), { databaseId: 12, headSha: run.head_sha });
  for (const untrusted of [{ event: "pull_request" }, { event: "pull_request_target" },
    { id: 13 }, { path: ".github/workflows/other.yml" }, { head_sha: "" },
    { repository: null }, { head_repository: { full_name: "another/fork" } }]) {
    assert.throws(() => selectedRun({ ...run, ...untrusted }, "12"), /trusted desktop/);
  }
});

test("pairs the CLI with the selected host before generating any bindings", () => {
  for (const v of ["0.10.0", "0.11.1"]) {
    checkVersions(v);
    checkVersions(v, "nsh " + v);
    checkVersions(v, "nsh " + v + " (9b9260c)");
  }
  for (const other of ["0.10.0", "0.11.0", "0.11.10", "0.11.1-dev", "0.11.1 (abcdef0 nightly 2026-12-30)"]) {
    assert.throws(() => checkVersions("0.11.1", "nsh " + other), /Expected NSH CLI 0\.11\.1/);
  }
  assert.throws(() => checkVersions("0.10.0", "nsh 0.11.1"), /Expected NSH CLI 0\.10\.0/);
  assert.throws(() => checkVersions("0.11.0"), /Unsupported NSH host/);
  assert.throws(() => checkVersions(undefined), /Unsupported NSH host/);
});
