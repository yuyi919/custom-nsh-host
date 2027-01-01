import hashlib
import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest
from unittest.mock import patch

from pack_native import pack_all, platform_index, pack_sdk, pack_release


class NativePackageTests(unittest.TestCase):
    def test_package_names_targets_and_contents(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for system, platform, cpu in (("linux", "linux", "x64"), ("windows", "win32", "x64"), ("macos", "darwin", "arm64")):
                host = f"runtime/{system}/nsh-{system}-host" + (".exe" if system == "windows" else "")
                with tarfile.open(root / f"dschat-native-{system}-{cpu}.tar.gz", "w:gz") as archive:
                    for name in (host, "native-modules.json", "licenses/FFF-MIT", "icons/lucide.ts", "tools/nsh-launch.exe"):
                        entry = tarfile.TarInfo(name)
                        data = b'{"sets":[{}]}' if name.endswith(".json") else b"abc"
                        entry.size = len(data)
                        archive.addfile(entry, io.BytesIO(data))
            (root / "dschat-gpui-windows-x64.tar.gz").touch()
            files = pack_all(root, "v0.0.3-dev.42")
            self.assertEqual(len(files), 3)
            for file in files:
                with tarfile.open(file) as package:
                    info = json.load(package.extractfile("package/package.json"))
                    self.assertEqual(info["name"], "@yuyi919/" + file.stem)
                    self.assertEqual(info["version"], "0.0.3-dev.42")
                    self.assertEqual(file.stem, f"nsh-host-native-{info['os'][0]}-{info['cpu'][0]}")
                    self.assertNotIn("scripts", info)
                    self.assertIn("package/licenses/FFF-MIT", package.getnames())
                    self.assertIn("package/native-modules.json", package.getnames())
                    self.assertIn("package/icons/lucide.ts", package.getnames())
                    binary, = [p for p in package if p.name.startswith("package/runtime/")]
                    self.assertTrue(binary.mode & 0o111)
                    self.assertEqual("package/tools/nsh-launch.exe" in package.getnames(), info["os"][0] == "win32")

    def test_legacy_archive_only_allowed_in_backfill(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            with tarfile.open(root / "dschat-native-linux-x64.tar.gz", "w:gz") as archive:
                for name in ("runtime/linux/nsh-linux-host", "icons/lucide.ts"):
                    entry = tarfile.TarInfo(name)
                    entry.size = 3
                    archive.addfile(entry, io.BytesIO(b"abc"))
            with self.assertRaisesRegex(ValueError, "native-modules.json"):
                pack_all(root, "v0.0.3-dev.42")
            package, = pack_all(root, "v0.0.0-dev.42", backfill=True)
            with tarfile.open(package) as archive:
                self.assertNotIn("package/native-modules.json", archive.getnames())

    @patch("pack_native.subprocess.check_output")
    def test_partial_release_inherits_latest_uploaded_platforms(self, gh):
        def release(version, date, *names, draft=False):
            return dict(tag_name=version, published_at=date, draft=draft,
                        assets=[dict(name=name + ".tgz", state="uploaded", digest="sha256:" + "a" * 64) for name in names])
        linux = "nsh-host-native-linux-x64"
        win = "nsh-host-native-win32-x64"
        mac = "nsh-host-native-darwin-arm64"
        missing = release("v0.0.3-dev.6", "2026-01-02", mac)
        missing["assets"][0]["digest"] = None
        gh.return_value = json.dumps([
            [missing, release("v0.0.3-dev.8", "2026-03-01", win, mac, draft=True),
             release("v0.0.3-dev.7", "2026-02-01", "nsh-host", "nsh-cli")],
            [release("v0.0.1", "2025-01-01", win),
             release("v0.0.0-dev.50134851153", "2026-01-01", win, linux)]
        ])
        with tempfile.TemporaryDirectory() as tmp:
            package = Path(tmp) / (linux + ".tgz")
            package.write_bytes(b"linux")
            platforms = platform_index("owner/host", "v0.0.3-dev.9", [package])
        base = "https://github.com/owner/host/releases/download"
        self.assertEqual(platforms, {
            "linux-x64": {"url": f"{base}/v0.0.3-dev.9/{linux}.tgz",
                          "sha256": hashlib.sha256(b"linux").hexdigest()},
            "win32-x64": {"url": f"{base}/v0.0.0-dev.50134851153/{win}.tgz",
                          "sha256": "a" * 64},
        })

    def test_sdk_contents(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            self.assertEqual(pack_release(root, "v0.0.3"), [])
            for name in ("bin/nsh-host.mjs", "lib/runtime.mjs", "lib/launcher.mjs", "lib/toolchains.json", "lib/helper.mjs", "lib/wasm.mjs", "lib/wasm.d.mts",
                         "lib/catalog.mjs", "lib/catalog.d.mts", "test/test.mjs"):
                path = root / name
                path.parent.mkdir(exist_ok=True)
                path.write_text("export {}")
            platforms = {"linux-x64": {"url": "https://example.com/linux.tgz", "sha256": "a" * 64}}
            package = pack_sdk(root, "v0.0.3-dev.42", platforms, source=root)
            self.assertEqual(package.name, "nsh-host.tgz")
            with tarfile.open(package) as archive:
                manifest = json.load(archive.extractfile("package/package.json"))
                self.assertEqual(manifest["name"], "@yuyi919/nsh-host")
                self.assertEqual(manifest["version"], "0.0.3-dev.42")
                self.assertEqual(manifest["type"], "module")
                self.assertEqual(manifest["bin"]["nsh-host"].removeprefix("./"), "bin/nsh-host.mjs")
                self.assertIn("package/lib/toolchains.json", archive.getnames())
                self.assertIn("package/lib/launcher.mjs", archive.getnames())
                self.assertEqual(manifest["exports"]["./launcher"], "./lib/launcher.mjs")
                self.assertEqual(manifest["exports"]["./runtime"], "./lib/runtime.mjs")
                for subpath in ("./wasm", "./catalog"):
                    entry = manifest["exports"][subpath]
                    for target in ("types", "default"):
                        self.assertIn("package/" + entry[target].removeprefix("./"), archive.getnames())
                self.assertEqual(manifest["nshPlatforms"], platforms)
                self.assertNotIn("optionalDependencies", manifest)
                self.assertNotIn("dependencies", manifest)
                self.assertTrue(archive.getmember("package/bin/nsh-host.mjs").mode & 0o111)
                self.assertIn("package/lib/helper.mjs", archive.getnames())
                self.assertNotIn("package/test/test.mjs", archive.getnames())
