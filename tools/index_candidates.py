"""Validate the candidates again after CI transfer and produce a portable index."""
import hashlib
import json
import os
from pathlib import Path
import sys


def file_hash(path):
    with path.open("rb") as content:
        return hashlib.file_digest(content, "sha256").hexdigest()


def main(root, output):
    manifests = sorted(root.glob("ONEIRIC-v*-manifest.json"))
    expected = os.environ["ONEIRIC_SOURCE"]
    if len(manifests) != 2:
        raise ValueError("expected two platform manifests")
    checks = {}
    profiles = {}
    for path in manifests:
        profile = json.loads(path.read_text(encoding="utf-8"))
        if profile["source_commit"] != expected:
            raise ValueError("platform artifacts came from different source")
        platform = profile["platform"]
        if platform in profiles or platform not in {"linux-x64", "windows-x64"}:
            raise ValueError("missing or repeated platform")
        profiles[platform] = profile
        records = profile["artifacts"] + [{"name": path.name, "size": path.stat().st_size,
                                            "sha256": file_hash(path)}]
        for record in records:
            name = record["name"]
            if name != Path(name).name or name in checks:
                raise ValueError("unsafe or repeated candidate asset name")
            file = root / name
            expected_hash = record["sha256"]
            if file.stat().st_size != record["size"] or file_hash(file) != expected_hash:
                raise ValueError(f"artifact verification failed for {name}")
            expected_sidecar = f"{expected_hash}  {name}"
            if (root / f"{name}.sha256").read_text(encoding="ascii").strip() != expected_sidecar:
                raise ValueError(f"bad published digest sidecar for {name}")
            checks[name] = expected_hash
    linux, windows = (profiles[k]["tests"] for k in ("linux-x64", "windows-x64"))
    if linux["version"] != windows["version"]:
        raise ValueError("platforms report different versions")
    if (linux["cognitive_checkpoint_sha256"] != windows["cognitive_checkpoint_sha256"]
        or linux["cognitive_study_sha256"] != windows["cognitive_study_sha256"]
        or linux["cognitive_model"] != windows["cognitive_model"]):
        raise ValueError("cognitive package state/study parity failed")
    output.mkdir(parents=True, exist_ok=True)
    (output / "SHA256SUMS").write_text(
        "".join(f"{digest}  {name}\n" for name, digest in sorted(checks.items())), encoding="ascii"
    )
    (output / "release-manifest.json").write_text(json.dumps({
        "state": "verified package candidate; not public release",
        "source_commit": expected,
        "version": linux["version"],
        "checkpoint_bytes_equal_across_platforms": linux["checkpoint_sha256"] == windows["checkpoint_sha256"],
        "study_bytes_equal_across_platforms": linux["study_sha256"] == windows["study_sha256"],
        "cognitive_checkpoint_bytes_equal_across_platforms": True,
        "cognitive_study_bytes_equal_across_platforms": True,
        "cognitive_model": linux["cognitive_model"],
        "platforms": profiles,
    }, indent=2) + "\n", encoding="utf-8")
    print("Independently checked package digests after artifact transfer.")


if __name__ == "__main__":
    main(Path(sys.argv[1]), Path(sys.argv[2]))
