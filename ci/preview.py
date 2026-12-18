"""Plan desktop builds and publish selected artifacts without executing their contents."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import zipfile

from pack_native import pack_release

PLATFORMS = {"windows-x64": "windows-2025", "linux-x64": "ubuntu-24.04", "macos-arm64": "macos-15"}
TARGETS = {
    f"{platform}-{component}": dict(os=runner, platform=platform, component=component)
    for platform, runner in PLATFORMS.items()
    for component in ("native", "gpui", "cli")
}
DEFAULTS = ("windows-x64-native", "windows-x64-gpui", "linux-x64-native")


def select(value, available):
    names = [name for name in re.split(r"[,\s]+", value.strip()) if name] if value.strip() else list(available)
    if not names or len(names) != len(set(names)):
        raise ValueError("Select at least one target, without duplicates")
    for name in names:
        if name not in TARGETS or name not in available:
            raise ValueError(f"Unknown or unavailable target: {name}. Available: {', '.join(available)}")
    return names


def api(path):
    return json.loads(subprocess.check_output(["gh", "api", f"repos/{os.environ['GITHUB_REPOSITORY']}/{path}"]))


def source(run_id):
    if not re.fullmatch(r"[1-9][0-9]*", run_id):
        raise ValueError("Use a numeric Actions run ID")
    run = api(f"actions/runs/{run_id}")
    if not (run["conclusion"] == "success" and run["path"] == ".github/workflows/hosts.yml"
            and run["event"] in ("push", "workflow_dispatch")
            and run["head_repository"]["full_name"] == os.environ["GITHUB_REPOSITORY"]
            and run["head_branch"] == os.environ["GITHUB_REF_NAME"]):
        raise ValueError("Choose a successful hosts.yml push or manual run from this repository and branch")
    return run["head_sha"]


def artifacts(run_id):
    items = api(f"actions/runs/{run_id}/artifacts?per_page=100")["artifacts"]
    return {item["name"]: item for item in items if item["name"] in TARGETS and not item["expired"]}


def plan(inputs, release):
    old = inputs.get("source_run_id", "").strip()
    custom = inputs.get("build_targets", "")
    if old:
        if not inputs.get("prerelease"):
            raise ValueError("Enable prerelease to publish an existing run")
        sha = source(old)
        names = list(artifacts(old))
    else:
        sha = os.environ["GITHUB_SHA"]
        if release or inputs.get("full"):
            names = list(TARGETS)
        elif custom.strip():
            names = select(custom, TARGETS)
        else:
            names = [n for n in DEFAULTS if inputs.get(n.replace("-x64-", "_"), True)]
        if not names:
            raise ValueError("No build targets selected")
    tag = inputs.get("prerelease_tag", "").strip()
    chosen = inputs.get("publish_targets", "")
    if inputs.get("prerelease"):
        tag = tag or "v0.0.3-dev." + os.environ["GITHUB_RUN_ID"]
        if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+-[A-Za-z0-9-]+(?:\.[A-Za-z0-9-]+)*", tag):
            raise ValueError("Expected a prerelease tag such as v0.0.3-windows.3")
        if any(ref["ref"] == f"refs/tags/{tag}" for ref in api(f"git/matching-refs/tags/{tag}")):
            raise ValueError("Tag already exists. Choose a new prerelease tag")
        selected = select(chosen, names)
    elif tag or chosen.strip():
        raise ValueError("Enable prerelease to use publication options")
    else:
        selected = []
    return dict(matrix=json.dumps({"include": [TARGETS[n] for n in names]}),
                source_run=old or os.environ["GITHUB_RUN_ID"], sha=sha, tag=tag,
                selected=",".join(selected), reuse="yes" if old else "no")


def download(item, name, directory):
    target = TARGETS[name]
    filename = f"dschat-{target['component']}-{target['platform']}.tar.gz"
    path = directory / filename
    repo = os.environ["GITHUB_REPOSITORY"]
    with tempfile.TemporaryFile() as raw:
        subprocess.run(["gh", "api", f"repos/{repo}/actions/artifacts/{item['id']}/zip"], stdout=raw, check=True)
        raw.seek(0)
        if "sha256:" + hashlib.file_digest(raw, "sha256").hexdigest() != item.get("digest"):
            raise ValueError(f"Artifact digest mismatch: {name}")
        with zipfile.ZipFile(raw) as archive:
            if archive.namelist() != [filename] or not archive.getinfo(filename).file_size:
                raise ValueError(f"Unexpected archive contents: {name}")
            archive.extract(filename, directory)
    return path


def publish():
    run_id = os.environ["SOURCE_RUN"]
    names = os.environ["SELECTED"].split(",")
    items = artifacts(run_id)
    repo = os.environ["GITHUB_REPOSITORY"]
    tag = os.environ["TAG"]
    with tempfile.TemporaryDirectory() as tmp:
        directory = Path(tmp)
        files = [download(items[name], name, directory) for name in names]
        files.extend(pack_release(directory, tag))
        checksums = directory / "SHA256SUMS"
        with checksums.open("w") as out:
            for path in files:
                with path.open("rb") as data:
                    print(hashlib.file_digest(data, "sha256").hexdigest(), path.name, sep="  ", file=out)
        print(checksums.read_text(), flush=True)
        notes = f"Unsigned preview from https://github.com/{repo}/actions/runs/{run_id}\n\nIncluded: {', '.join(names)}"
        if (directory / "nsh-host.tgz").exists():
            notes += f"\n\nSDK source https://github.com/{repo}/tree/{os.environ['GITHUB_SHA']}/sdk"
        subprocess.run(["gh", "release", "create", tag, "--repo", repo, "--target", os.environ["SOURCE_SHA"],
                        "--prerelease", "--latest=false", "--title", f"Custom NSH Host {tag}",
                        "--notes", notes, *files, checksums], check=True)


if __name__ == "__main__":
    if sys.argv[1] == "plan":
        outputs = plan(json.loads(os.environ["INPUTS"]) or {}, os.environ["RELEASE"] == "true")
        with open(os.environ["GITHUB_OUTPUT"], "a") as output:
            for key, value in outputs.items():
                print(f"{key}={value}", file=output)
    elif sys.argv[1] == "publish":
        publish()
    else:
        raise SystemExit("Expected plan or publish")
