"""Ship notices from the pinned source archives, including our path dependency."""
import io
from pathlib import Path
import tarfile
import tomllib

from ci.upstream import GHOSTTY, crate, source_url

FILES = {
    "windows": ("license-apache-2.0", "license-mit"),
    "csv": ("LICENSE-MIT", "UNLICENSE"),
    "csv-core": ("LICENSE-MIT", "UNLICENSE"),
    "cap-std": ("LICENSE-MIT", "LICENSE-APACHE"),
    "cap-primitives": ("LICENSE-MIT", "LICENSE-APACHE"),
    "image": ("LICENSE-MIT", "LICENSE-APACHE"),
    "serde_json": ("LICENSE-MIT", "LICENSE-APACHE"),
    "zip": ("LICENSE",),
    "url": ("LICENSE-MIT", "LICENSE-APACHE"),
    "base64": ("LICENSE-MIT", "LICENSE-APACHE"),
    "dirs": ("LICENSE-MIT", "LICENSE-APACHE"),
    "sha2": ("LICENSE-MIT", "LICENSE-APACHE"),
    "nix": ("LICENSE",),
    "nsh-ghostty": ("LICENSE", "NOTICE", "THIRD_PARTY_LICENSES.md"),
    "ghostty-vt": ("LICENSE",),
    "ghostty-vt-sys": ("LICENSE", "LICENSE-GHOSTTY"),
    "portable-pty": ("LICENSE.md",),
    "process-wrap": ("LICENSE-APACHE", "LICENSE-MIT"),
    "cpal": ("LICENSE",),
    "ureq": ("LICENSE-APACHE", "LICENSE-MIT"),
    "crossbeam-queue": ("LICENSE-APACHE", "LICENSE-MIT"),
}


def notices(lock):
    packages = tomllib.loads(Path(lock).read_text(encoding="utf8"))["package"]
    for name, files in FILES.items():
        matches = [p for p in packages if p["name"] == name]
        if not matches:
            raise ValueError(f"Missing {name} in {lock}")
        for package in matches:
            if name == "nsh-ghostty":
                if package["version"] != GHOSTTY["version"] or "source" in package:
                    raise ValueError("Expected the prepared nsh-ghostty crate")
                package = GHOSTTY
            prefix = f"{name}-{package['version']}"
            with tarfile.open(fileobj=io.BytesIO(crate(package)), mode="r:gz") as archive:
                for filename in files:
                    yield f"{prefix}-{filename}", archive.extractfile(f"{prefix}/{filename}").read()
    yield "Terminal.txt", (
        "nsh-ghostty is linked with its Canvas renderer. Its Cargo manifest has been "
        "adapted for this NSH version. The pinned ghostty-vt and "
        "ghostty-vt-sys crates declare Apache-2.0. The underlying libghostty-vt is MIT. "
        "portable-pty is used separately. The upstream NOTICE also lists optional features.\n"
    ).encode()

    yield "MPL-2.0.txt", Path(__file__).with_name("MPL-2.0.txt").read_bytes()
    sources = [
        "This product includes Symphonia under the Mozilla Public License 2.0.",
        "The following unmodified source packages are available from crates.io.",
        "See MPL-2.0.txt. Each line gives a source URL and its SHA-256 digest.", "",
    ]
    for p in packages:
        if p["name"] == "symphonia" or p["name"].startswith("symphonia-"):
            sources.append(f"{source_url(p)}  {p['checksum']}")
    yield "Audio-Sources.txt", ("\n".join(sources) + "\n").encode("utf8")
