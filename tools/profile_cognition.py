"""Windows headless resource sampling; never launches a native observation window."""
import argparse
import json
from pathlib import Path
import subprocess
import time
from profile_native import resources

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binary", type=Path)
parser.add_argument("output", type=Path)
args = parser.parse_args()
args.output.mkdir(parents=True, exist_ok=False)
rows = []
for population in (64,256,512):
    for enabled in (False,True):
        name = f"p{population}-{'hierarchical-contextual' if enabled else 'legacy-wrapper'}"
        checkpoint = (args.output / f"{name}.json").resolve()
        command = [str(args.binary.resolve()),"cognitive","--seed","44041","--population",str(population),
            "--ticks","100","--memory","hierarchical" if enabled else "legacy",
            "--controller","contextual" if enabled else "global","--output",str(checkpoint)]
        samples = []
        start = time.monotonic()
        with (args.output / f"{name}.log").open("wb") as log:
            proc = subprocess.Popen(command,stdout=log,stderr=log,creationflags=subprocess.CREATE_NO_WINDOW)
            while proc.poll() is None:
                if time.monotonic()-start > 120:
                    proc.kill();proc.wait();raise TimeoutError(name)
                try:
                    samples.append(resources(proc.pid))
                except OSError:
                    if proc.poll() is None: raise
                time.sleep(0.02)
            if proc.returncode: raise RuntimeError(name)
        rows.append({"scenario":name,"wall_seconds_including_io":time.monotonic()-start,
            "checkpoint_bytes":checkpoint.stat().st_size,"resource_samples":samples,
            "sampled_max_rss_bytes":max((s["rss_bytes"] for s in samples),default=None),
            "sampled_cpu_seconds":max((s["cpu_seconds"] for s in samples),default=None)})
        print(name,flush=True)
(args.output / "resources.json").write_text(json.dumps(rows,indent=2)+"\n",encoding="utf-8")
