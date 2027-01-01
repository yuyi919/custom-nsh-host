"""Build one desktop binary, check its target, and preserve executable bits in tar."""
import argparse
import json
import os
from pathlib import Path
import subprocess
import sys
import tarfile
import tempfile

from ci.notices import notices
from ci.upstream import NSH_VERSION

ROOT = Path(__file__).resolve().parent


ASSETS = ROOT / "target/icon-assets"


def smoke(binary):
    with tempfile.TemporaryDirectory() as tmp:
        app = Path(tmp)
        (app / "lucide.ts").write_bytes((ASSETS / "lucide.ts").read_bytes())
        for src in (ROOT / "smoke").iterdir():
            if src.is_file():
                (app / src.name).write_bytes(src.read_bytes())
        (app / "Search.test.tsx").write_text(
            'import { expect, test } from "nsh/test";\n'
            'import { Fff } from "baldron-nsh-native";\n'
            'test("search from TSX", async () => {\n'
            f'  const hits = await Fff.search({json.dumps(str(app))}, "App.tsx");\n'
            '  expect(hits).toContain("App.tsx");\n'
            '});\n', encoding="utf-8")
        subprocess.run([binary, "build", "--release", "-o", "out"], cwd=app, check=True)
        if not (app / "out/bundle.nshc").stat().st_size:
            raise SystemExit("Empty bundle")
        subprocess.run([binary, "test"], cwd=app, check=True)


def main():
    os.chdir(ROOT)
    parser = argparse.ArgumentParser()
    parser.add_argument("component", choices=["cli", "native", "gpui"])
    parser.add_argument("platform", choices=["linux-x64", "windows-x64", "macos-arm64"])
    args = parser.parse_args()
    system = args.platform.split("-")[0]
    triple = {"linux": "x86_64-unknown-linux-gnu", "windows": "x86_64-pc-windows-msvc",
              "macos": "aarch64-apple-darwin"}[system]
    if f"host: {triple}" not in subprocess.check_output(["rustc", "-vV"], text=True).splitlines():
        raise SystemExit("Use a runner matching the selected target")
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target")).resolve()
    pkg = {"cli": "nsh-cli", "native": f"nsh-{system}-host", "gpui": "nsh-gpui-host"}[args.component]
    manifest = "nsh/crates/gpui/Cargo.toml" if args.component == "gpui" else "nsh/Cargo.toml"
    cmd = ["cargo", "build", "--locked", "--release", "--manifest-path", manifest,
           "--target-dir", target, "-p", pkg]
    if system == "macos" and args.component == "gpui":
        cmd += ["--features", "runtime-shaders"]
    subprocess.run(cmd, check=True)
    name = ("nsh" if args.component == "cli" else pkg) + (".exe" if system == "windows" else "")
    binary = target / "release" / name
    if args.component == "cli":
        smoke(binary)
    launcher = None
    if system == "windows" and args.component == "native":
        subprocess.run(["cargo", "build", "--locked", "--release", "--manifest-path",
                        "launcher/Cargo.toml", "--target-dir", target], check=True)
        launcher = target / "release/nsh-launch.exe"
        subprocess.run([sys.executable, "ci/smoke_launcher.py", launcher], check=True, timeout=90)
    Path("dist").mkdir(exist_ok=True)
    with tarfile.open(f"dist/dschat-{args.component}-{args.platform}.tar.gz", "w:gz") as archive:
        folder = "bin" if args.component == "cli" else f"runtime/{system if args.component == 'native' else 'gpui'}"
        archive.add(binary, arcname=f"{folder}/{name}")
        if launcher:
            archive.add(launcher, arcname="tools/nsh-launch.exe")
        if args.component == "native":
            description = subprocess.check_output([binary, "--describe-custom-nsh"], timeout=30)
            registry = json.loads(description)
            if registry.get("nsh") != NSH_VERSION:
                raise ValueError(f"Expected an NSH {NSH_VERSION} registry")
            sets = registry["sets"]
            exports = {s["specifier"]: {e["name"] for e in s["exports"]} for s in sets}
            required = {"Fff", "QuickSearch"} if system == "windows" else {"Fff"}
            required.update({"WasmInstance", "Ghostty", "GhosttyTerminal", "GhosttyProvider",
                             "GhosttySession", "LocalPty", "AudioDeck", "FileTools",
                             "Sdr", "SqliteStore", "HeedStore", "VectorIndex", "LocalCatalog"})
            if not required <= exports["baldron-nsh-native"] or "Icon" not in exports["nsh-icon"]:
                raise ValueError("Incomplete Native registry")
            declarations = next(s["declarations"] for s in sets if s["specifier"] == "baldron-nsh-native")
            for method in ("setLoop", "queueFile", "transition", "setMix", "gitStatus", "analyze", "preview",
                           "copyFile", "verifyArchive", "verifySha256", "static instantiate", "static open",
                           "playFileAsync", "streamFileAsync", "playUrlAsync", "jaccard", "overlap",
                           "intersect", "union", "difference", "searchFiltered", "importFromTool",
                           "transformWithTool", "cancelTool", "indexInfo", "resetIndex", "retag",
                           "links", "link", "unlink", "recommend", "setSdr", "recall"):
                if f"  {method}(" not in declarations:
                    raise ValueError(f"Missing Native method {method}")
            if "transformWithTool(id: number, roles: (string)[], semantic: boolean)" not in declarations:
                raise ValueError("LocalCatalog is missing role-scoped transforms")
            path = target / "native-modules.json"
            path.write_bytes(description)
            archive.add(path, arcname=path.name)
        with tempfile.TemporaryDirectory() as tmp:
            for filename, data in notices(Path(manifest).with_name("Cargo.lock")):
                file = Path(tmp) / filename
                file.write_bytes(data)
                archive.add(file, arcname="licenses/" + filename)
        archive.add("nsh/LICENSE-APACHE", arcname="licenses/NSH-APACHE")
        if system == "windows":
            archive.add("quick-search/LICENSE", arcname="licenses/VeloFiles-MIT")
        archive.add("FFF-LICENSE", arcname="licenses/FFF-MIT")
        archive.add(ASSETS / "lucide.ts", arcname="icons/lucide.ts")
        for license_file in ASSETS.glob("*-LICENSE"):
            archive.add(license_file, arcname="licenses/" + license_file.name)
        archive.add("README.md", arcname="README.md")


if __name__ == "__main__":
    main()
