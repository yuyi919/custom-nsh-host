"""Real Win32 process-tree tests for the executable going into the Native archive."""
import ctypes
from ctypes import wintypes
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

LEADER = r"""
import ctypes, json, os, pathlib, subprocess, sys, time
assert not ctypes.windll.kernel32.GetConsoleWindow(), "unexpected console"
assert sys.argv[1:] == ["spaced value", "双引号\" & $", ""]
print("stdout", flush=True)
print("stderr", file=sys.stderr, flush=True)
child = subprocess.Popen([sys.executable, "-c", "import time;time.sleep(60)"])
pathlib.Path("pids.tmp").write_text(json.dumps([os.getpid(), child.pid]))
os.replace("pids.tmp", "pids.json")
while not pathlib.Path("stop").exists():
    time.sleep(.03)
sys.exit(37)
"""


def exercise(launcher, mode):
    import json
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.WaitForSingleObject.argtypes = [wintypes.HANDLE, wintypes.DWORD]
    kernel.CloseHandle.argtypes = [wintypes.HANDLE]
    with tempfile.TemporaryDirectory(prefix="nsh launch ") as root:
        owner = subprocess.Popen([sys.executable, "-c", "import time;time.sleep(60)"])
        child = subprocess.Popen([launcher, str(owner.pid), sys.executable, "-c", LEADER,
                                  "spaced value", '双引号" & $', ""],
                                 cwd=root, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                                 creationflags=subprocess.CREATE_NO_WINDOW)
        handles = []
        try:
            ready = Path(root) / "pids.json"
            until = time.monotonic() + 10
            while not ready.exists():
                if child.poll() is not None or time.monotonic() > until:
                    child.kill()
                    raise AssertionError(child.communicate(timeout=5))
                time.sleep(.05)
            for pid in json.loads(ready.read_text()):
                handles.append(kernel.OpenProcess(0x100000, False, pid))  # SYNCHRONIZE
                assert handles[-1], ctypes.get_last_error()
            if mode == "owner":
                owner.terminate()
            elif mode == "cancel":
                child.terminate()
            else:
                (Path(root) / "stop").touch()
            code = child.wait(timeout=10)
            assert code == 37 if mode == "leader" else code != 0, (mode, code)
            assert all(kernel.WaitForSingleObject(handle, 5000) == 0 for handle in handles), mode
            out, err = child.communicate(timeout=3)
            assert (out.strip(), err.strip()) == (b"stdout", b"stderr"), (out, err)
            print(f"nsh-launch: {mode} cleaned up both processes", flush=True)
        finally:
            for handle in handles:
                kernel.CloseHandle(handle)
            for proc in (child, owner):
                if proc.poll() is None:
                    proc.kill()
                proc.wait(timeout=5)


if __name__ == "__main__":
    if os.name != "nt":
        raise SystemExit("Requires a Windows runner")
    for reason in ("leader", "owner", "cancel"):
        exercise(Path(sys.argv[1]).resolve(), reason)
