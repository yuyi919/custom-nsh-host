"""Build OS-specific npm tarballs from the Native assets of a release."""
import json
from pathlib import Path
import re
import subprocess
import sys
import tarfile
import tempfile

SYSTEMS = {"windows": "win32", "linux": "linux", "macos": "darwin"}


def pack(archive, tag):
    match = re.fullmatch(r"dschat-native-(windows|linux|macos)-(x64|arm64)\.tar\.gz", archive.name)
    if not match:
        raise ValueError(archive.name)
    system, cpu = match.groups()
    platform = SYSTEMS[system]
    package = f"nsh-host-native-{platform}-{cpu}"
    executable = f"runtime/{system}/nsh-{system}-host" + (".exe" if system == "windows" else "")
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        with tarfile.open(archive, "r:gz") as source:
            for member in source:
                if not member.isfile():
                    raise ValueError(f"Unexpected archive entry: {member.name}")
                if member.name in (executable, "native-modules.json") or member.name.startswith(("licenses/", "icons/")):
                    source.extract(member, root, filter="data")
        binary = root / executable
        if not binary.stat().st_size:
            raise ValueError("Empty Native host")
        binary.chmod(0o755)
        manifest = {
            "name": "@yuyi919/" + package,
            "version": tag.removeprefix("v"),
            "os": [platform], "cpu": [cpu],
            "repository": "github:yuyi919/custom-nsh-host",
            "license": "SEE LICENSE IN licenses/",
            "files": ["native-modules.json", "runtime", "licenses", "icons"],
            "exports": {"./package.json": "./package.json"},
        }
        (root / "package.json").write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf8")
        subprocess.run(["npm", "pack", "--ignore-scripts", "--silent"], cwd=root, check=True)
        result, = root.glob("*.tgz")
        dest = archive.with_name(package + ".tgz")
        dest.write_bytes(result.read_bytes())
        return dest


def pack_all(directory, tag):
    return [pack(path, tag) for path in sorted(directory.glob("dschat-native-*.tar.gz"))]


if __name__ == "__main__":
    for file in pack_all(Path(sys.argv[1]), sys.argv[2]):
        print(file)
