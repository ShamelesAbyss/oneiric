"""Stage only the qualified RIDGE assets and index the real evidence screenshot."""
import hashlib
import json
import os
from pathlib import Path
import shutil
import sys


def sha(path):
    with path.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()


def main(received, index, evidence, out):
    tag = os.environ["RELEASE_TAG"]
    source = os.environ["ONEIRIC_SOURCE"]
    manifest = json.loads((index / "release-manifest.json").read_text(encoding="utf-8"))
    if (
        manifest["source_commit"] != source
        or manifest["version"] != f"oneiric {tag[1:]}"
        or not manifest["checkpoint_bytes_equal_across_platforms"]
        or not manifest["study_bytes_equal_across_platforms"]
        or not manifest["cognitive_checkpoint_bytes_equal_across_platforms"]
        or not manifest["cognitive_study_bytes_equal_across_platforms"]
    ):
        raise ValueError("release requires the exact source, version, and cross-platform replay parity")

    stem = f"ONEIRIC-{tag}"
    expected = {
        f"{stem}-windows-x64.zip",
        f"{stem}-windows-x64.exe",
        f"{stem}-linux-x64.tar.gz",
        f"{stem}-linux-x64-startup.png",
        f"{stem}-windows-x64-manifest.json",
        f"{stem}-linux-x64-manifest.json",
    }
    recorded = {}
    for row in (index / "SHA256SUMS").read_text(encoding="ascii").splitlines():
        digest, file = row.split("  ", 1)
        if file not in expected or file in recorded or sha(received / file) != digest:
            raise ValueError(f"unexpected candidate or checksum mismatch: {file}")
        recorded[file] = digest
    if set(recorded) != expected:
        raise ValueError("missing qualified packages")

    for item in manifest["platforms"].values():
        if item["tests"]["desktop"]["status"] != "native_window_observed":
            raise ValueError("package did not produce a verified native window")
    capture = evidence / "ridge-native.png"
    with capture.open("rb") as f:
        png = f.read(24)
    if png[:16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR":
        raise ValueError("evidence capture is not a PNG")
    if int.from_bytes(png[16:20], "big") < 1120 or int.from_bytes(png[20:24], "big") < 760:
        raise ValueError("evidence capture is too small")

    out.mkdir()
    for file in sorted(recorded):
        shutil.copyfile(received / file, out / file)
    capture_name = f"{stem}-ridge-evidence-linux.png"
    shutil.copyfile(capture, out / capture_name)
    recorded[capture_name] = sha(out / capture_name)
    cognitive = evidence / "noctilucent-native.png"
    header = cognitive.read_bytes()[:24]
    if header[:16] != b"\x89PNG\r\n\x1a\n\x00\x00\x00\x0dIHDR" or int.from_bytes(header[16:20],"big") < 1120 or int.from_bytes(header[20:24],"big") < 760:
        raise ValueError("cognitive native capture missing or truncated")
    cognitive_name = f"{stem}-cognitive-inspector-linux.png"
    shutil.copyfile(cognitive,out / cognitive_name)
    recorded[cognitive_name] = sha(out / cognitive_name)
    manifest["cognitive_capture"] = {"name": cognitive_name,"source_commit":source,"sha256":recorded[cognitive_name]}
    manifest["state"] = "qualified for stable distribution"
    manifest["ridge_evidence_capture"] = {
        "name": capture_name,
        "source_commit": source,
        "sha256": recorded[capture_name],
        "host": "Linux GitHub Actions virtual display",
    }
    release_manifest = out / "release-manifest.json"
    release_manifest.write_text(json.dumps(manifest, indent=2) + "\n", encoding="utf-8")
    recorded[release_manifest.name] = sha(release_manifest)
    (out / "SHA256SUMS").write_text(
        "".join(f"{digest}  {name}\n" for name, digest in sorted(recorded.items())),
        encoding="ascii",
    )


if __name__ == "__main__":
    main(*(Path(arg) for arg in sys.argv[1:]))
