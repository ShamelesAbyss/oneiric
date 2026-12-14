"""Measure explicit native scenarios. CPU resources exclude other processes; no FPS claims.

Windows stdlib only. Native UI reports separately identify UI preparation timings.
"""
import argparse
import ctypes
from ctypes import wintypes
import itertools
import json
from pathlib import Path
import subprocess
import time


class Counters(ctypes.Structure):
    _fields_ = [("cb", wintypes.DWORD), ("faults", wintypes.DWORD)] + [
        (name, ctypes.c_size_t) for name in
        ("peak_rss", "rss", "peak_paged", "paged", "peak_nonpaged", "nonpaged", "private", "peak_private")]


def resources(pid):
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = (wintypes.HANDLE,)
    kernel.GetProcessTimes.argtypes = (wintypes.HANDLE,) + (ctypes.POINTER(wintypes.FILETIME),) * 4
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    psapi.GetProcessMemoryInfo.argtypes = (wintypes.HANDLE, ctypes.POINTER(Counters), wintypes.DWORD)
    handle = kernel.OpenProcess(0x1000 | 0x0010, False, pid)
    if not handle:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        times = [wintypes.FILETIME() for _ in range(4)]
        if not kernel.GetProcessTimes(handle, *(ctypes.byref(t) for t in times)):
            raise ctypes.WinError(ctypes.get_last_error())
        counter = Counters()
        counter.cb = ctypes.sizeof(counter)
        if not psapi.GetProcessMemoryInfo(handle, ctypes.byref(counter), counter.cb):
            raise ctypes.WinError(ctypes.get_last_error())
        seconds = sum((t.dwHighDateTime << 32) + t.dwLowDateTime for t in times[2:]) / 10_000_000
        return {"cpu_seconds": seconds, "rss_bytes": counter.rss, "private_bytes": counter.private}
    finally:
        kernel.CloseHandle(handle)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("binary", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--seconds", type=int, default=5, choices=range(2, 301))
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    args.output.mkdir(parents=True, exist_ok=False)
    results = []
    for population, size, quality, active in itertools.product(
        (64, 256, 512), ((1920, 1080), (2560, 1440)), ("low", "high"), (False, True)
    ):
        name = f"p{population}-{size[0]}x{size[1]}-{quality}-{'active' if active else 'paused'}"
        report = (args.output / f"{name}.json").resolve()
        argv = [str(binary), "observe", "--population", str(population), "--width", str(size[0]),
                "--height", str(size[1]), "--quality", quality, "--profile-output", str(report),
                "--seconds", str(args.seconds)]
        if active:
            argv.append("--active")
        with (args.output / f"{name}.log").open("wb") as log:
            proc = subprocess.Popen(argv, stdout=log, stderr=log)
            samples = []
            start = time.monotonic()
            try:
                while proc.poll() is None:
                    if time.monotonic() - start > args.seconds + 30:
                        raise TimeoutError(name)
                    try:
                        samples.append(resources(proc.pid))
                    except OSError:
                        if proc.poll() is None:
                            raise
                    time.sleep(0.2)
                if proc.returncode != 0 or not report.is_file():
                    raise RuntimeError(f"native scenario failed: {name}; inspect its log")
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    proc.wait(timeout=10)
        data = json.loads(report.read_text(encoding="utf-8"))
        data["scenario"] = name
        data["requested_logical_size"] = size
        data["resource_samples"] = samples
        if samples:
            data["sampled_process_cpu_seconds"] = samples[-1]["cpu_seconds"]
            data["sampled_peak_rss_bytes"] = max(s["rss_bytes"] for s in samples)
            data["sampled_peak_private_bytes"] = max(s["private_bytes"] for s in samples)
        results.append(data)
        print(name, flush=True)
    (args.output / "matrix.json").write_text(json.dumps(results, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
