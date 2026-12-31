"""Catch incompatible DX12 types before the Windows compiler reaches wgpu-hal."""
from pathlib import Path
import tomllib
import unittest

from ci.upstream import GHOSTTY, NSH_VERSION


class WindowsLocks(unittest.TestCase):
    def test_d3d12_windows_crate_matches_allocator(self):
        for lock in (Path(__file__).resolve().parents[1] / "locks").glob("*.lock"):
            packages = tomllib.loads(lock.read_text(encoding="utf8"))["package"]
            for hal in (p for p in packages if p["name"] == "wgpu-hal"):
                for dep in hal.get("dependencies", []):
                    if dep.split()[0] != "gpu-allocator":
                        continue
                    with self.subTest(lock=lock.name, hal=hal["version"]):
                        allocator, = [p for p in packages if p["name"] == "gpu-allocator"
                                      and dep in (p["name"], f'{p["name"]} {p["version"]}')]
                        # The two crates exchange ID3D12Device values directly.
                        def windows(pkg):
                            return [d for d in pkg["dependencies"] if d.split()[0] == "windows"]
                        self.assertEqual(windows(hal), windows(allocator))

    def test_ghostty_uses_one_local_nsh_and_no_extra_gpu_or_pty(self):
        root = Path(__file__).resolve().parents[1]
        for lock in [root / "native/Cargo.lock", *(root / "locks").glob("*.lock")]:
            with self.subTest(lock=lock.name):
                packages = tomllib.loads(lock.read_text(encoding="utf8"))["package"]
                for name in ("nsh-core", "nsh-base", "nsh-macros"):
                    instance, = [p for p in packages if p["name"] == name]
                    self.assertNotIn("source", instance)
                    self.assertEqual(instance["version"], NSH_VERSION)
                ghostty, = [p for p in packages if p["name"] == "nsh-ghostty"]
                self.assertNotIn("source", ghostty)
                self.assertEqual(ghostty["version"], GHOSTTY["version"])
                dependencies = {dep.split()[0] for dep in ghostty["dependencies"]}
                self.assertTrue({"nsh-core", "nsh-base", "ghostty-vt"} <= dependencies)
                self.assertFalse({"wgpu", "portable-pty"} & dependencies)

    def test_folio_helper_has_no_parallel_storage_or_index(self):
        root = Path(__file__).resolve().parents[1]
        packages = tomllib.loads((root / "examples/bookmarks/Cargo.lock").read_text(encoding="utf8"))["package"]
        names = {pkg["name"] for pkg in packages}
        self.assertTrue({"folio-tool", "htmd", "dom_smoothie", "ort"} <= names)
        self.assertFalse({"lmdb-master-sys", "libsqlite3-sys", "heed", "tantivy",
                          "charabia", "roaring", "rusqlite", "hannoy"} & names)

    def test_storage_uses_one_lmdb_library_and_compatible_bitmaps(self):
        root = Path(__file__).resolve().parents[1]
        for lock in [root / "native/Cargo.lock", *(root / "locks").glob("*.lock")]:
            with self.subTest(lock=lock.name):
                packages = tomllib.loads(lock.read_text(encoding="utf8"))["package"]
                storage = {p["name"]: p for p in packages}
                for name in ("lmdb-master-sys", "roaring", "libsqlite3-sys"):
                    self.assertEqual(sum(p["name"] == name for p in packages), 1)
                native = storage["baldron-nsh-native"]["dependencies"]
                self.assertEqual(storage["process-wrap"]["version"], "11.0.0")
                for forbidden in ("tantivy", "charabia", "ort", "dom_smoothie", "htmd"):
                    self.assertNotIn(forbidden, storage)
                for package in ("hannoy", "roaring", "rusqlite", "heed", "blake3", "anyhow", "serde"):
                    self.assertIn(package, {dep.split()[0] for dep in native})
                # A candidate bitmap can be passed by reference only if both
                # crates use the same roaring type and heed transaction type.
                for dep in storage["hannoy"]["dependencies"]:
                    if dep.split()[0] in {"heed", "roaring"}:
                        self.assertIn(dep, native)
