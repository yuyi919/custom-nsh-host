"""Apply the same statically linked registry to the NSH compiler and desktop hosts."""
from pathlib import Path, PurePosixPath
import hashlib
import io
import os
import tarfile
import shutil
import subprocess

from ci.upstream import GHOSTTY, NSH_REV, NSH_VERSION, crate as load_crate

ROOT = Path(__file__).resolve().parent
os.chdir(ROOT)
if not Path("nsh").exists():
    subprocess.run(["git", "clone", "--depth=1", f"--branch=v{NSH_VERSION}",
                    "https://github.com/longbridge/nsh.git", "nsh"], check=True)
if subprocess.check_output(["git", "-C", "nsh", "rev-parse", "HEAD"], text=True).strip() != NSH_REV:
    raise SystemExit(f"Expected NSH {NSH_VERSION} ({NSH_REV}). Move the old nsh/ checkout aside and rerun prepare.py.")

# Cargo's patch table cannot satisfy ^0.10 with 0.11. Only change the
# NSH requirements in a private copy, never edit Cargo's shared registry.
ghostty = Path(".nsh-deps/nsh-ghostty")
with tarfile.open(fileobj=io.BytesIO(load_crate(GHOSTTY)), mode="r:gz") as archive:
    for member in archive:
        if not member.isfile():
            continue
        rel = PurePosixPath(member.name).relative_to(f"nsh-ghostty-{GHOSTTY['version']}")
        if ".." in rel.parts:
            raise ValueError("Invalid nsh-ghostty archive path")
        if rel.parts[:2] != ("native", "src") and str(rel) not in ("Cargo.toml", "LICENSE", "NOTICE"):
            continue
        data = archive.extractfile(member).read()
        if str(rel) == "Cargo.toml":
            manifest = data.decode("utf-8")
            for name in ("nsh-core", "nsh-base"):
                old = f'[dependencies.{name}]\nversion = "0.10.0"'
                if manifest.count(old) != 1:
                    raise ValueError(f"Unexpected {name} dependency in nsh-ghostty")
                manifest = manifest.replace(old, f'[dependencies.{name}]\nversion = "={NSH_VERSION}"')
            data = manifest.encode()
        dest = ghostty / rel
        if not dest.exists() or dest.read_bytes() != data:
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_bytes(data)

# nsh-ghostty uses both crates. Its components and the host must share types.
for directory, prefix in [("nsh", "crates"), ("nsh/crates/gpui", "..")]:
    workspace = Path(directory) / "Cargo.toml"
    original = body = workspace.read_text(encoding="utf-8")
    if "[patch.crates-io]" not in body:
        body += '\n[patch.crates-io]\n'
    marker = "[patch.crates-io]\n"
    for name in ["nsh-core", "nsh-base"]:
        dependency = f'{name} = {{ path = "{prefix}/{name}" }}'
        if dependency not in body.split(marker, 1)[1].split("\n[", 1)[0].splitlines():
            body = body.replace(marker, marker + dependency + "\n", 1)
    if body != original:
        workspace.write_text(body, encoding="utf-8")

for name in ["nsh-cli", "nsh-linux-host", "nsh-macos-host", "nsh-windows-host", "gpui/nsh-gpui-host"]:
    crate = Path("nsh/crates") / name
    src = crate / "src/main.rs"
    manifest = crate / "Cargo.toml"
    rel = os.path.relpath("native", crate).replace(os.sep, "/")
    icon_dep = 'nsh-icon = "=0.2.5"\n'
    custom_sets = "baldron_nsh_native::registry(), nsh_icon::registry()"
    for path, old, new in [
        (src, "vec![nsh_base::registry()]", "vec![nsh_base::registry(), " + custom_sets + "]"),
        (manifest, "[dependencies]\n", f'[dependencies]\nbaldron-nsh-native = {{ path = "{rel}" }}\n{icon_dep}'),
    ]:
        data = path.read_text(encoding="utf-8")
        if new in data:
            continue
        if data.count(old) != 1:
            raise SystemExit(f"Unexpected upstream layout in {path}")
        path.write_text(data.replace(old, new), encoding="utf-8")

    if name in ("nsh-linux-host", "nsh-windows-host", "nsh-macos-host"):
        data = src.read_text(encoding="utf-8")
        if "--describe-custom-nsh" not in data:
            marker = "fn main() -> std::process::ExitCode {"
            assert data.count(marker) == 1
            src.write_text(data.replace(marker, marker + """
    if std::env::args().nth(1).as_deref() == Some("--describe-custom-nsh") {
        let sets = [""" + custom_sets + """];
        println!("{}", baldron_nsh_native::describe_host(&sets));
        return std::process::ExitCode::SUCCESS;
    }"""), encoding="utf-8")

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
