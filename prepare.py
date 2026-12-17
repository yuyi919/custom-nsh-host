"""Apply the same statically linked registry to the NSH compiler and desktop hosts."""
from pathlib import Path
import os
import shutil
import subprocess

REV = "138a434c038b0d7604eb8eaf82719aeb882629b2"
ROOT = Path(__file__).resolve().parent
os.chdir(ROOT)
if not Path("nsh").exists():
    subprocess.run(["git", "clone", "--depth=1", "--branch=v0.10.0",
                    "https://github.com/longbridge/nsh.git", "nsh"], check=True)
if subprocess.check_output(["git", "-C", "nsh", "rev-parse", "HEAD"], text=True).strip() != REV:
    raise SystemExit("Unexpected NSH revision")

for name in ["nsh-cli", "nsh-linux-host", "nsh-macos-host", "nsh-windows-host", "gpui/nsh-gpui-host"]:
    crate = Path("nsh/crates") / name
    src = crate / "src/main.rs"
    manifest = crate / "Cargo.toml"
    rel = os.path.relpath("native", crate).replace(os.sep, "/")
    for path, old, new in [
        (src, "vec![nsh_base::registry()]", "vec![nsh_base::registry(), dschat_native::registry()]"),
        (manifest, "[dependencies]\n", f'[dependencies]\ndschat-native = {{ path = "{rel}" }}\n'),
    ]:
        data = path.read_text(encoding="utf-8")
        if new in data:
            continue
        if data.count(old) != 1:
            raise SystemExit(f"Unexpected upstream layout in {path}")
        path.write_text(data.replace(old, new), encoding="utf-8")

for name, directory in [("desktop", "nsh"), ("gpui", "nsh/crates/gpui")]:
    lock = Path("locks") / (name + ".lock")
    if lock.exists():
        shutil.copyfile(lock, Path(directory) / "Cargo.lock")
