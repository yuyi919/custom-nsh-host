"""Install both real npm archives in an isolated app before publishing."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess

from pack_native import pack, pack_sdk

PREPARE = """
import { copyFileSync } from "node:fs";
import { prepare } from "@yuyi919/nsh-host/launcher";
prepare({
  requireHost: true, verify: true,
  download(url, dest) {
    if (url !== "https://example.invalid/native.tgz") throw Error("Unexpected URL");
    copyFileSync(process.env.TEST_NATIVE_TGZ, dest);
  },
});
"""


def smoke_sdk(root, directory=Path("dist")):
    windows = os.name == "nt"
    system, target = ("windows", "win32-x64") if windows else ("linux", "linux-x64")
    app = root / "SDK consumer"
    app.mkdir()
    tag = "v0.0.3-dev.1"
    source = directory / f"dschat-native-{system}-x64.tar.gz"
    archive = root / source.name
    shutil.copyfile(source, archive)
    native = pack(archive, tag)
    with native.open("rb") as file:
        sha = hashlib.file_digest(file, "sha256").hexdigest()
    sdk = pack_sdk(root, tag, {target: {"url": "https://example.invalid/native.tgz", "sha256": sha}})
    (app / "package.json").write_text('{"private":true}', encoding="utf8")
    (app / "nsh.json").write_text(json.dumps(dict(name="Imports", id="dev.baldron.imports",
                                                  version="1.0.0", build=1, entry="App.tsx")))
    (app / "App.tsx").write_text("""
import { mount } from "nsh";
import { Fff, LocalCatalog } from "baldron-nsh-native";
import { Icon } from "nsh-icon";
import { Search } from "nsh-icon-lucide";
console.log(Fff, LocalCatalog);
mount(() => <Icon icon={Search} />);
""", encoding="utf8")
    tools = Path("playground/node_modules/.cache/nsh-host/toolchain").resolve()
    env = dict(os.environ, TEST_NATIVE_TGZ=str(native),
               NSH_TOOLCHAIN_CACHE=os.environ.get("NSH_TOOLCHAIN_CACHE") or str(tools))
    for key in ("NSH_BIN", "NSH_HOST_DIR", "NSH_BACKEND", "NSH_RUNTIME"):
        env.pop(key, None)

    def run(*args, capture=False):
        return subprocess.run(args, cwd=app, env=env, check=True, timeout=300,
                              stdout=subprocess.PIPE if capture else None).stdout

    run("npm.cmd" if windows else "npm", "install", "--offline", "--no-fund", "--no-audit",
        "--ignore-scripts", sdk)
    cli = ["node", "node_modules/@yuyi919/nsh-host/bin/nsh-host.mjs"]
    # Download the real pinned compiler before substituting only the as-yet
    # unpublished Native archive. Subsequent invocations must be cache hits.
    env["NSH_BACKEND"] = "cli"
    run(*cli, "setup")
    del env["NSH_BACKEND"]
    run("node", "--input-type=module", "-e", PREPARE)
    result = json.loads(run(*cli, "doctor", "--require-host", "--json", capture=True))
    assert Path(result["binary"]).is_file() and result["source"] == "SDK " + tag[1:]
    if windows:
        assert Path(result["supervisor"]).is_file()
    run(*cli, "bytecode", "--require-host")
    assert (app / ".nsh/out/ci-bundle/bundle.nshc").stat().st_size
