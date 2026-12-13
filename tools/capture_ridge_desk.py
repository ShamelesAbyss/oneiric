#!/usr/bin/env python3
"""Capture the native replay panel from a real Linux/X11 test window."""
import argparse
import os
from pathlib import Path
import re
import subprocess
import tempfile
import time

def capture(binary, archive, output):
    assert os.environ.get("DISPLAY"), "X11 display required"
    with tempfile.TemporaryDirectory(prefix="ridge-native-") as tmp:
        env = {**os.environ, "WGPU_BACKEND": "vulkan", "LIBGL_ALWAYS_SOFTWARE": "1",
               "XDG_RUNTIME_DIR": tmp}
        log = Path(tmp) / "desktop.log"
        with log.open("wb") as quiet:
            proc = subprocess.Popen([str(binary), "open-ridge-desk", "--input", str(archive)],
                                    env=env, stdout=quiet, stderr=quiet)
            try:
                deadline = time.monotonic() + 30
                while time.monotonic() < deadline and proc.poll() is None:
                    views = subprocess.check_output(["xwininfo", "-root", "-tree"],
                                                    text=True, timeout=5)
                    match = re.search(r'(0x[0-9a-fA-F]+) "ONEIRIC \| Ridge Evidence verified"', views)
                    if match:
                        time.sleep(0.8)
                        assert proc.poll() is None, "native window exited before capture"
                        subprocess.run(["import", "-window", match[1], str(output)],
                                       check=True, timeout=15)
                        width, height, colors = map(int, subprocess.check_output(
                            ["identify", "-format", "%w %h %k", str(output)],
                            text=True, timeout=15).split())
                        assert width >= 1120 and height >= 760 and colors >= 32, "empty or truncated native capture"
                        print(f"Verified real native panel: {width}x{height}, {colors} colors")
                        return
                    if "Ridge Evidence not verified" in views:
                        raise RuntimeError("native evidence replay rejected the fixture")
                    time.sleep(0.25)
                raise RuntimeError(f"verified native window not observed: {log.read_text(errors='replace')[-2500:]}")
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    try:
                        proc.wait(timeout=6)
                    except subprocess.TimeoutExpired:
                        proc.kill()
                        proc.wait()

if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("archive", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    assert not args.output.exists(), "refusing to replace existing screenshot"
    capture(args.binary.resolve(strict=True), args.archive.resolve(strict=True), args.output)
