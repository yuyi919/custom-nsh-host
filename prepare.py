"""Apply the same statically linked registry to the NSH compiler and desktop hosts."""
from pathlib import Path
import hashlib
import io
import os
import tarfile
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

# nsh-ghostty uses both crates. Its components and the host must share types.
for directory, prefix in [("nsh", "crates"), ("nsh/crates/gpui", "..")]:
    workspace = Path(directory) / "Cargo.toml"
    body = workspace.read_text()
    if "[patch.crates-io]" not in body:
        body += '\n[patch.crates-io]\n'
    marker = "[patch.crates-io]\n"
    for name in ["nsh-core", "nsh-base"]:
        dependency = f'{name} = {{ path = "{prefix}/{name}" }}'
        if dependency not in body.split(marker, 1)[1].split("\n[", 1)[0].splitlines():
            body = body.replace(marker, marker + dependency + "\n", 1)
    if body != workspace.read_text():
        workspace.write_text(body)

for name in ["nsh-cli", "nsh-linux-host", "nsh-macos-host", "nsh-windows-host", "gpui/nsh-gpui-host"]:
    crate = Path("nsh/crates") / name
    src = crate / "src/main.rs"
    manifest = crate / "Cargo.toml"
    rel = os.path.relpath("native", crate).replace(os.sep, "/")
    # macOS already has an optional icon dependency and registers it with nshm.
    icon_dep = 'nsh-icon = "=0.2.5"\n'
    custom_sets = "baldron_nsh_native::registry(), nsh_icon::registry()"
    registry = custom_sets
    if name == "nsh-macos-host":
        icon_dep = ""
        registry = custom_sets.replace("nsh_icon::", '#[cfg(not(feature = "nshm"))] nsh_icon::')
        data = manifest.read_text().replace(', "dep:nsh-icon"', '').replace(
            'nsh-icon = { workspace = true, optional = true }', 'nsh-icon = "=0.2.5"')
        manifest.write_text(data)
    for path, old, new in [
        (src, "vec![nsh_base::registry()]", "vec![nsh_base::registry(), " + registry + "]"),
        (manifest, "[dependencies]\n", f'[dependencies]\nbaldron-nsh-native = {{ path = "{rel}" }}\n{icon_dep}'),
    ]:
        data = path.read_text(encoding="utf-8")
        # Migrate an existing checkout prepared with the previous crate name.
        migrated = data.replace("dschat_native::", "baldron_nsh_native::").replace(
            "dschat-native = { path =", "baldron-nsh-native = { path =")
        if migrated != data:
            path.write_text(migrated, encoding="utf-8")
            data = migrated
        if path == src:
            data = data.replace("vec![nsh_base::registry(), baldron_nsh_native::registry()]", old)
        elif new not in data:
            data = data.replace(f'baldron-nsh-native = {{ path = "{rel}" }}\n', "")
        if new in data:
            continue
        if data.count(old) != 1:
            raise SystemExit(f"Unexpected upstream layout in {path}")
        path.write_text(data.replace(old, new), encoding="utf-8")

    if name in ("nsh-linux-host", "nsh-windows-host", "nsh-macos-host"):
        data = src.read_text()
        if "--describe-custom-nsh" not in data:
            marker = "fn main() -> std::process::ExitCode {"
            assert data.count(marker) == 1
            src.write_text(data.replace(marker, marker + """
    if std::env::args().nth(1).as_deref() == Some("--describe-custom-nsh") {
        let sets = [""" + custom_sets + """];
        println!("{}", baldron_nsh_native::describe_host(&sets));
        return std::process::ExitCode::SUCCESS;
    }"""))

for name, directory in [("desktop", "nsh"), ("gpui", "nsh/crates/gpui")]:
    lock = Path("locks") / (name + ".lock")
    if lock.exists():
        shutil.copyfile(lock, Path(directory) / "Cargo.lock")

# Lucide's Rust registry is empty. Ship its actual TS exports with each host.
assets = Path("target/icon-assets")
assets.mkdir(parents=True, exist_ok=True)
for package, checksum, files in [
    ("nsh-icon", "a432f0b1c3d327f27edc24ceef7cb7b7c964f1eea99ef06e311978ac7d2e81cf",
     {"LICENSE": "nsh-icon-LICENSE"}),
    ("nsh-icon-lucide", "a8ca069318be77d76a5a703c8bd88d9160d388a19266fb59dc42de152ff3e163",
     {"LICENSE": "nsh-icon-lucide-LICENSE", "tsx/index.ts": "lucide.ts"}),
]:
    stem = package + "-0.2.5"
    crate = assets / (stem + ".crate")
    data = crate.read_bytes() if crate.exists() else subprocess.check_output([
        "curl", "-fsSL", "--retry", "3", f"https://static.crates.io/crates/{package}/{stem}.crate"])
    if hashlib.sha256(data).hexdigest() != checksum:
        raise SystemExit(f"Invalid checksum for {stem}")
    crate.write_bytes(data)
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as archive:
        for source, dest in files.items():
            (assets / dest).write_bytes(archive.extractfile(f"{stem}/{source}").read())
