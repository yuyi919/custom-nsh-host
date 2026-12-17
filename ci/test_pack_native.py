import io
import json
from pathlib import Path
import tarfile
import tempfile
import unittest

from pack_native import pack_all


class NativePackageTests(unittest.TestCase):
    def test_package_names_targets_and_contents(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            for system, platform, cpu in (("linux", "linux", "x64"), ("windows", "win32", "x64"), ("macos", "darwin", "arm64")):
                host = f"runtime/{system}/nsh-{system}-host" + (".exe" if system == "windows" else "")
                with tarfile.open(root / f"dschat-native-{system}-{cpu}.tar.gz", "w:gz") as archive:
                    for name in (host, "native-modules.json", "licenses/FFF-MIT", "icons/lucide.ts"):
                        entry = tarfile.TarInfo(name)
                        entry.size = 3
                        archive.addfile(entry, io.BytesIO(b"abc"))
            (root / "dschat-gpui-windows-x64.tar.gz").touch()
            files = pack_all(root, "v0.0.0-dev.42")
            self.assertEqual(len(files), 3)
            for file in files:
                with tarfile.open(file) as package:
                    info = json.load(package.extractfile("package/package.json"))
                    self.assertEqual(info["name"], "@yuyi919/" + file.stem)
                    self.assertEqual(info["version"], "0.0.0-dev.42")
                    self.assertEqual(file.stem, f"nsh-host-native-{info['os'][0]}-{info['cpu'][0]}")
                    self.assertNotIn("scripts", info)
                    self.assertIn("package/licenses/FFF-MIT", package.getnames())
                    self.assertIn("package/native-modules.json", package.getnames())
                    self.assertIn("package/icons/lucide.ts", package.getnames())
                    binary, = [p for p in package if p.name.startswith("package/runtime/")]
                    self.assertTrue(binary.mode & 0o111)
