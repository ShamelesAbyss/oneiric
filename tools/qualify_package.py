"""Build a review candidate and exercise the exact extracted binary; stdlib only."""
import argparse
import gzip
import hashlib
import json
import os
import platform
from pathlib import Path
import re
import shutil
import struct
import subprocess
import tarfile
import tempfile
import time
import tomllib
import zipfile


def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def sidecar(path):
    path.with_name(path.name + ".sha256").write_text(
        f"{digest(path)}  {path.name}\n", encoding="ascii", newline="\n"
    )


def machine_check(binary, system):
    with binary.open("rb") as f:
        if system == "windows-x64":
            header = f.read(64)
            if header[:2] != b"MZ":
                raise ValueError("missing DOS header")
            f.seek(struct.unpack_from("<I", header, 60)[0])
            if f.read(6) != b"PE\0\0\x64\x86":
                raise ValueError("not Windows PE x64")
        else:
            header = f.read(20)
            if header[:6] != b"\x7fELF\x02\x01" or header[18:20] != b"\x3e\x00":
                raise ValueError("not Linux ELF x64")


def write_zip(out, src, names):
    with zipfile.ZipFile(out, "w", compression=zipfile.ZIP_DEFLATED, compresslevel=9) as archive:
        for name in names:
            info = zipfile.ZipInfo(src.name + "/" + name, (1980, 1, 1, 0, 0, 0))
            info.compress_type = zipfile.ZIP_DEFLATED
            info.external_attr = 0o100644 << 16
            archive.writestr(info, (src / name).read_bytes(), compresslevel=9)


def write_tgz(out, src, names):
    with out.open("wb") as sink, gzip.GzipFile(fileobj=sink, mode="wb", mtime=0, filename="") as gz:
        with tarfile.open(fileobj=gz, mode="w") as archive:
            for name in names:
                p = src / name
                info = tarfile.TarInfo(src.name + "/" + name)
                info.mode = 0o755 if name == "oneiric" else 0o644
                info.size = p.stat().st_size
                with p.open("rb") as data:
                    archive.addfile(info, data)


def extract_owned(archive, member):
    """Read only the known self-generated binary entry, not arbitrary archive paths."""
    if archive.suffix == ".zip":
        with zipfile.ZipFile(archive) as stream:
            return stream.read(member)
    with tarfile.open(archive, "r:gz") as stream:
        entry = stream.extractfile(member)
        if entry is None:
            raise ValueError("missing packaged binary")
        with entry:
            return entry.read()


def launch(binary, *argv, cwd, env=None):
    return subprocess.run(
        [str(binary), *argv], cwd=cwd, env=env, check=True,
        capture_output=True, encoding="utf-8", timeout=60
    ).stdout.strip()


def native_smoke(binary, root, system, screenshot):
    if system == "linux-x64":
        path = shutil.which("xwininfo")
        if not path or not os.environ.get("DISPLAY"):
            return {"status": "not_attempted", "reason": "X11 display is unavailable"}
        env = {**os.environ, "WGPU_BACKEND": "vulkan", "LIBGL_ALWAYS_SOFTWARE": "1"}
        runtime = root / "xdg"
        runtime.mkdir(mode=0o700)
        env["XDG_RUNTIME_DIR"] = str(runtime)
        logs = root / "desktop.log"
        with logs.open("wb") as quiet:
            proc = subprocess.Popen([str(binary)], cwd=root, env=env, stdout=quiet, stderr=quiet)
            try:
                for _ in range(20):
                    time.sleep(0.5)
                    if proc.poll() is not None:
                        return {"status": "failed", "reason": logs.read_text(errors="replace")[-2500:]}
                    views = subprocess.check_output([path, "-root", "-tree"], text=True)
                    if "ONEIRIC · Artificial Dream Architecture" in views:
                        time.sleep(1)
                        if proc.poll() is not None:
                            return {"status": "failed", "reason": logs.read_text(errors="replace")[-2500:]}
                        if screenshot and shutil.which("import"):
                            subprocess.run(["import", "-window", "root", str(screenshot)], check=True, timeout=15)
                            colors = subprocess.check_output(["identify", "-format", "%k", str(screenshot)], text=True, timeout=15)
                            if int(colors) < 32:
                                return {"status": "failed", "reason": "native startup image appears blank"}
                        return {"status": "native_window_observed", "backend": "Linux software Vulkan/X11"}
                return {"status": "failed", "reason": "no ONEIRIC window found within ten seconds"}
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    proc.wait(timeout=8)
    else:
        # Verify launch and a live window separately from CLI qualification.
        # This does not test physical GPU performance or mouse interactions.
        script = """
$ErrorActionPreference='Stop'
$out=Join-Path $env:ONEIRIC_SMOKE "gui-stdout.log"
$err=Join-Path $env:ONEIRIC_SMOKE "gui-stderr.log"
$p=Start-Process -FilePath $env:ONEIRIC_EXACT -WorkingDirectory $env:ONEIRIC_SMOKE -RedirectStandardOutput $out -RedirectStandardError $err -PassThru
try {
  for($i=0; $i -lt 20; $i++){
    Start-Sleep -Milliseconds 500
    $p.Refresh()
    if($p.HasExited){ Write-Output "exited:$($p.ExitCode)"; exit 0 }
    if($p.MainWindowHandle -ne 0 -and $p.MainWindowTitle -like 'ONEIRIC*'){
      Start-Sleep -Seconds 2
      $p.Refresh()
      if ($p.HasExited) { Write-Output "exited:$($p.ExitCode)"; exit 0 }
      if ($p.MainWindowHandle -ne 0) { Write-Output "native_window_observed"; exit 0 }
    }
  }
  Write-Output "no_window"
} finally { if(!$p.HasExited){Stop-Process -Id $p.Id -Force} }
"""
        attempts = []
        for backend in (None, "dx12"):
            env = {**os.environ, "ONEIRIC_EXACT": str(binary), "ONEIRIC_SMOKE": str(root)}
            if backend is not None:
                env["WGPU_BACKEND"] = backend
            for name in ("gui-stdout.log", "gui-stderr.log"):
                (root / name).unlink(missing_ok=True)
            result = subprocess.run(["powershell", "-NoProfile", "-Command", script],
                                    env=env, text=True, capture_output=True, timeout=30)
            raw = result.stdout.strip().splitlines()
            status = raw[-1] if result.returncode == 0 and raw else "launch_error"
            if status == "native_window_observed":
                return {"status": status, "backend": backend or "default Windows WGPU",
                        "host": "Windows hosted worker"}
            diagnostics = result.stderr
            for name in ("gui-stdout.log", "gui-stderr.log"):
                path = root / name
                if path.exists():
                    diagnostics += "\n" + path.read_text(encoding="utf-8", errors="replace")
            attempts.append({"backend": backend or "default Windows WGPU", "status": status,
                             "diagnostics": diagnostics.strip()[-2500:]})
        return {"status": "not_verified", "attempts": attempts}


def verify_extracted(binary, expected_version, root, require_frozen, system, capture):
    env = {**os.environ, "RAYON_NUM_THREADS": "2"}
    v = launch(binary, "--version", cwd=root, env=env)
    if v != f"oneiric {expected_version}":
        raise ValueError(f"unexpected package version: {v}")
    launch(binary, "init", "--seed", "44041", "--population", "12", "--output", "init.json", cwd=root, env=env)
    launch(binary, "resume", "--input", "init.json", "--ticks", "18", "--output", "part.json", cwd=root, env=env)
    launch(binary, "resume", "--input", "part.json", "--ticks", "18", "--output", "split.json", cwd=root, env=env)
    launch(binary, "resume", "--input", "init.json", "--ticks", "36", "--output", "whole.json", cwd=root, env=env)
    state = json.loads((root / "whole.json").read_text(encoding="utf-8"))
    if (root / "split.json").read_bytes() != (root / "whole.json").read_bytes() or state["simulation"]["tick"] != 36:
        raise ValueError("the packaged resume is not byte deterministic")
    for workers in ("1", "2"):
        launch(binary, "study", "--replicates", "4", "--founders", "4", "--training-ticks", "24",
               "--output", f"study-{workers}.json", cwd=root, env={**env, "RAYON_NUM_THREADS": workers})
    study1, study2 = [root / n for n in ["study-1.json", "study-2.json"]]
    study = json.loads(study1.read_text(encoding="utf-8"))
    if study1.read_bytes() != study2.read_bytes() or len(study["blocks"]) != 4:
        raise ValueError("the packaged study is not byte deterministic")
    if require_frozen and any(study["contrasts"][1]["by_seed"]):
        raise ValueError("frozen negative control unexpectedly changed")
    launch(binary, "cognitive", "--population", "8", "--ticks", "0", "--output", "cog-init.json", cwd=root, env=env)
    launch(binary, "cognitive", "--input", "cog-init.json", "--ticks", "18", "--output", "cog-part.json", cwd=root, env=env)
    launch(binary, "cognitive", "--input", "cog-part.json", "--ticks", "18", "--output", "cog-split.json", cwd=root, env=env)
    launch(binary, "cognitive", "--input", "cog-init.json", "--ticks", "36", "--output", "cog-whole.json", cwd=root, env=env)
    if (root / "cog-split.json").read_bytes() != (root / "cog-whole.json").read_bytes():
        raise ValueError("packaged cognitive continuation differs")
    for workers in ("1", "2"):
        launch(binary, "cognitive-study", "--blocks", "4", "--founders", "4", "--training-ticks", "24",
               "--output", f"cog-study-{workers}.json", cwd=root, env={**env, "RAYON_NUM_THREADS": workers})
    if (root / "cog-study-1.json").read_bytes() != (root / "cog-study-2.json").read_bytes():
        raise ValueError("packaged cognitive study differs across workers")
    launch(binary, "audit-cognitive-study", "--input", "cog-study-1.json", cwd=root, env=env)
    output = {
        "cognitive_model": json.loads((root / "cog-whole.json").read_text(encoding="utf-8"))["model_version"],
        "cognitive_checkpoint_sha256": digest(root / "cog-whole.json"),
        "cognitive_study_sha256": digest(root / "cog-study-1.json"),
        "version": v, "checkpoint_model": state["model_version"],
        "checkpoint_tick": 36, "checkpoint_sha256": digest(root / "whole.json"),
        "study_sha256": digest(study1), "study_blocks": 4,
        "desktop": native_smoke(binary, root, system, capture),
    }
    print(json.dumps(output, indent=2))
    return output


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--binary", type=Path, required=True)
    p.add_argument("--platform", choices=["linux-x64", "windows-x64"], required=True)
    p.add_argument("--source-sha", required=True)
    p.add_argument("--version", help="expected Cargo version; inferred from Cargo.toml by default")
    p.add_argument("--out", type=Path, required=True)
    p.add_argument("--require-linux-desktop", action="store_true")
    p.add_argument("--require-windows-desktop", action="store_true")
    args = p.parse_args()
    with Path("Cargo.toml").open("rb") as cargo:
        source_version = tomllib.load(cargo)["package"]["version"]
    if args.version is not None and args.version != source_version:
        raise ValueError("requested version differs from the source package")
    args.version = source_version
    if not re.fullmatch(r"[0-9a-f]{40}", args.source_sha):
        raise ValueError("expected an exact source SHA")
    checked_out = subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip()
    if checked_out != args.source_sha:
        raise ValueError("source SHA differs from checkout")
    win = args.platform == "windows-x64"
    if win != (platform.system() == "Windows"):
        raise ValueError("different host platform cannot qualify this binary")
    args.out.mkdir(parents=True, exist_ok=True)
    out = args.out.resolve()
    stem = f"ONEIRIC-v{args.version}-{args.platform}"
    suffix = ".zip" if win else ".tar.gz"
    binary_name = "oneiric.exe" if win else "oneiric"
    exe = args.binary.resolve()
    machine_check(exe, args.platform)
    name = "WINDOWS-TEST.md" if win else "LINUX-TEST.md"
    capture = None if win else out / f"{stem}-startup.png"
    with tempfile.TemporaryDirectory(prefix="oneiric-package-") as temp:
        tmp = Path(temp)
        folder = tmp / stem
        sources = {
            f"{binary_name}": exe,
            "README.md": Path("README.md"),
            "LICENSE": Path("LICENSE"),
            name: Path("docs/releases/native-acceptance.md"),
            "RELEASE-NOTES.md": Path("docs/releases") / f"v{args.version}.md",
        }
        for path in sorted(Path("docs").rglob("*")):
            if path.is_file():
                sources[path.as_posix()] = path
        for key, source in sources.items():
            file = folder / key
            file.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(source, file)
        archive = out / (stem + suffix)
        names = sorted(sources)
        (write_zip if win else write_tgz)(archive, folder, names)
        extracted = tmp / "extracted" / binary_name
        extracted.parent.mkdir()
        extracted.write_bytes(extract_owned(archive, stem + "/" + binary_name))
        if not win:
            extracted.chmod(0o755)
        if digest(extracted) != digest(exe):
            raise ValueError("packaged executable bytes differ from build")
        verification = verify_extracted(extracted, args.version, tmp, True, args.platform, capture)
        if args.require_linux_desktop and (win or verification["desktop"]["status"] != "native_window_observed"):
            raise RuntimeError("Linux desktop startup did not qualify")
        if args.require_windows_desktop and (not win or verification["desktop"]["status"] != "native_window_observed"):
            raise RuntimeError("Windows desktop startup did not qualify")
        artifacts = [archive]
        if win:
            standalone = out / (stem + ".exe")
            shutil.copyfile(extracted, standalone)
            artifacts.append(standalone)
        if capture and capture.exists():
            artifacts.append(capture)
        for artifact in artifacts:
            sidecar(artifact)
        path = out / f"{stem}-manifest.json"
        path.write_text(json.dumps({
            "schema": 1, "qualification": "review candidate", "platform": args.platform,
            "source_commit": args.source_sha, "executable_sha256": digest(extracted),
            "artifacts": [{"name": x.name, "size": x.stat().st_size, "sha256": digest(x)} for x in artifacts],
            "tests": verification,
        }, indent=2) + "\n", encoding="utf-8", newline="\n")
        sidecar(path)


if __name__ == "__main__":
    main()
