"""Package Native binaries and pin the SDK to their release URLs and SHA-256 digests."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile

SYSTEMS = {"windows": "win32", "linux": "linux", "macos": "darwin"}
SDK = Path(__file__).resolve().parents[1] / "sdk"
PACKAGES = {"nsh-host-native-linux-x64", "nsh-host-native-win32-x64", "nsh-host-native-darwin-arm64"}


def npm_pack(root, manifest, dest):
    (root / "package.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf8")
    npm = "npm.cmd" if os.name == "nt" else "npm"
    subprocess.run([npm, "pack", "--ignore-scripts", "--silent"], cwd=root, check=True)
    result, = root.glob("*.tgz")
    shutil.copyfile(result, dest)
    return dest


def pack(archive, tag, *, backfill=False):
    match = re.fullmatch(r"dschat-native-(windows|linux|macos)-(x64|arm64)\.tar\.gz", archive.name)
    if not match:
        raise ValueError(archive.name)
    system, cpu = match.groups()
    platform = SYSTEMS[system]
    package = f"nsh-host-native-{platform}-{cpu}"
    executable = f"runtime/{system}/nsh-{system}-host" + (".exe" if system == "windows" else "")
    files = {executable, "native-modules.json"}
    launcher = "tools/nsh-launch.exe"
    if system == "windows":
        files.add(launcher)
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        with tarfile.open(archive, "r:gz") as source:
            for member in source:
                if not member.isfile():
                    raise ValueError(f"Unexpected archive entry: {member.name}")
                if member.name in files or member.name.startswith(("licenses/", "icons/")):
                    source.extract(member, root, filter="data")
        registry = root / "native-modules.json"
        if not backfill or registry.exists():
            if not registry.exists() or not json.loads(registry.read_bytes()).get("sets"):
                raise ValueError(f"Missing or empty native-modules.json in {archive.name}")
        if not (root / "icons/lucide.ts").is_file():
            raise ValueError(f"Missing icons/lucide.ts in {archive.name}")
        binary = root / executable
        if not binary.stat().st_size:
            raise ValueError("Empty Native host")
        binary.chmod(0o755)
        if system == "windows" and (not backfill or (root / launcher).exists()):
            if not (root / launcher).is_file() or not (root / launcher).stat().st_size:
                raise ValueError("Missing or empty Windows launcher")
            (root / launcher).chmod(0o755)
        manifest = {
            "name": "@yuyi919/" + package,
            "version": tag.removeprefix("v"),
            "os": [platform], "cpu": [cpu],
            "repository": "github:yuyi919/custom-nsh-host",
            "license": "SEE LICENSE IN licenses/",
            "files": ["native-modules.json", "runtime", "licenses", "icons", "tools"],
            "exports": {"./package.json": "./package.json"},
        }
        return npm_pack(root, manifest, archive.with_name(package + ".tgz"))


def pack_all(directory, tag, *, backfill=False):
    return [pack(path, tag, backfill=backfill) for path in sorted(directory.glob("dschat-native-*.tar.gz"))]


def platform_index(repo, tag, packages):
    # Include prereleases and pre-SDK releases. A CLI-only release changes no platform.
    versions = {}
    for path in packages:
        with path.open("rb") as data:
            versions[path.stem] = (tag, hashlib.file_digest(data, "sha256").hexdigest())
    if not PACKAGES <= versions.keys():
        pages = json.loads(subprocess.check_output([
            "gh", "api", "--paginate", "--slurp", f"repos/{repo}/releases?per_page=100"
        ]))
        published = [r for page in pages for r in page if not r["draft"] and r["published_at"]]
        for release in sorted(published, key=lambda r: r["published_at"], reverse=True):
            previous = release["tag_name"]
            if not re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.-]+)?", previous):
                continue
            for asset in release["assets"]:
                package = asset["name"].removesuffix(".tgz")
                digest = re.fullmatch(r"sha256:([0-9a-f]{64})", asset.get("digest") or "")
                if (package in PACKAGES and asset["name"].endswith(".tgz")
                        and asset["state"] == "uploaded" and digest):
                    versions.setdefault(package, (previous, digest[1]))
    return {
        name.removeprefix("nsh-host-native-"): {
            "url": f"https://github.com/{repo}/releases/download/{version}/{name}.tgz",
            "sha256": digest,
        }
        for name, (version, digest) in sorted(versions.items())
    }


def pack_sdk(directory, tag, platforms, source=SDK):
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        for folder in ("bin", "lib"):
            shutil.copytree(source / folder, root / folder)
        (root / "bin/nsh-host.mjs").chmod(0o755)
        for name in ("runtime.mjs", "launcher.mjs", "toolchains.json"):
            if not (root / "lib" / name).is_file():
                raise ValueError(f"Missing SDK file {name}")
        manifest = {
            "name": "@yuyi919/nsh-host",
            "version": tag.removeprefix("v"),
            "repository": "github:yuyi919/custom-nsh-host",
            "type": "module",
            "bin": {"nsh-host": "./bin/nsh-host.mjs"},
            "exports": {"./launcher": "./lib/launcher.mjs", "./runtime": "./lib/runtime.mjs",
                        "./package.json": "./package.json",
                        "./catalog": {"types": "./lib/catalog.d.mts", "default": "./lib/catalog.mjs"},
                        "./wasm": {"types": "./lib/wasm.d.mts", "default": "./lib/wasm.mjs"}},
            "files": ["bin", "lib"],
            "nshPlatforms": platforms,
        }
        return npm_pack(root, manifest, directory / "nsh-host.tgz")


def pack_release(directory, tag):
    packages = pack_all(directory, tag)
    if packages:
        platforms = platform_index(os.environ["GITHUB_REPOSITORY"], tag, packages)
        packages.append(pack_sdk(directory, tag, platforms))
    return packages


if __name__ == "__main__":
    parser = argparse.ArgumentParser()
    parser.add_argument("directory", type=Path)
    parser.add_argument("tag")
    parser.add_argument("--backfill", action="store_true", help="Only attach platform packages to legacy releases")
    args = parser.parse_args()
    if args.backfill:
        files = pack_all(args.directory, args.tag, backfill=True)
    else:
        files = pack_release(args.directory, args.tag)
    for file in files:
        print(file)
