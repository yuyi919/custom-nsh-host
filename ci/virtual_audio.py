"""An isolated Linux null sink. Read back audio instead of trusting a play flag."""
import array
from contextlib import contextmanager
import os
from pathlib import Path
import subprocess
import tempfile
import time


def _stop(child):
    child.terminate()
    try:
        child.wait(timeout=10)
    except subprocess.TimeoutExpired:
        child.kill()
        child.wait()


@contextmanager
def output(env):
    if os.name == "nt":
        yield env
        return
    with tempfile.TemporaryDirectory(prefix="nsh-audio-") as folder:
        root = Path(folder)
        socket = root / "native"
        config = root / "alsa.conf"
        config.write_text("pcm.!default { type pulse }\nctl.!default { type pulse }\n")
        settings = dict(env, PULSE_RUNTIME_PATH=str(root / "runtime"),
                        PULSE_STATE_PATH=str(root / "state"), PULSE_COOKIE=str(root / "cookie"),
                        PULSE_SERVER="unix:" + str(socket), ALSA_CONFIG_PATH=str(config),
                        PLAYGROUND_REQUIRE_AUDIO="1")
        Path(settings["PULSE_RUNTIME_PATH"]).mkdir(mode=0o700)
        server = subprocess.Popen([
            "pulseaudio", "-n", "--exit-idle-time=-1", "--disable-shm=yes",
            "-L", "module-native-protocol-unix socket=" + str(socket),
            "-L", "module-null-sink sink_name=nsh rate=48000 channels=2 format=float32le norewinds=1",
        ], env=settings)
        try:
            for _ in range(100):
                if server.poll() is not None:
                    raise RuntimeError("Virtual audio server exited")
                if socket.exists() and subprocess.run(
                        ["pactl", "info"], env=settings, capture_output=True, timeout=5).returncode == 0:
                    break
                time.sleep(0.05)
            else:
                raise RuntimeError("Virtual audio server did not start")
            yield settings
        finally:
            _stop(server)


@contextmanager
def verify_signal(env):
    if os.name == "nt":
        yield
        return
    with tempfile.TemporaryFile() as capture:
        monitor = subprocess.Popen(["parec", "--device=nsh.monitor", "--format=float32le",
                                    "--rate=48000", "--channels=2", "--latency-msec=100", "--raw"],
                                   env=env, stdout=capture)
        try:
            yield
        finally:
            _stop(monitor)
        capture.seek(0)
        peak = 0
        count = 0
        while chunk := capture.read(64 * 1024):
            samples = array.array("f")
            samples.frombytes(chunk[:len(chunk) // 4 * 4])
            peak = max(peak, max(map(abs, samples), default=0))
            count += sum(abs(s) > 0.0001 for s in samples)
        print(f"Virtual audio captured {count} non-silent samples, peak {peak:.4f}", flush=True)
        if count < 100 or not 0.002 < peak <= 1:
            raise ValueError("No usable audio output from the packaged host")
