#!/usr/bin/env python3
"""Run a release gameplay capture and retain timings and the child process peak RSS.
Usage: python3 tools/measure_showcase.py OUTPUT.txt [game arguments...]
Run one invocation per process: getrusage records this invocation's child only.
"""
import datetime
import platform
import resource
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
if len(sys.argv) < 2:
    raise SystemExit(__doc__)
output = root / sys.argv[1]
output.parent.mkdir(parents=True, exist_ok=True)
command = ['./target/release/resinal', *sys.argv[2:]]
revision = subprocess.run(['git', 'rev-parse', 'HEAD'], cwd=root, capture_output=True, text=True, check=True).stdout.strip()
result = subprocess.run(command, cwd=root, capture_output=True, text=True, check=False)
rss = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss
# macOS reports bytes; Linux reports KiB.
rss_mib = rss / (1024 * 1024 if sys.platform == 'darwin' else 1024)
report = (f"Date: {datetime.datetime.now(datetime.timezone.utc).isoformat()}\n"
          f"Platform: {platform.platform()} ({platform.machine()})\n"
          f"Source revision: {revision}\n"
          f"Command: {' '.join(command)}\n"
          f"Exit: {result.returncode}\n"
          f"Child process peak RSS: {rss_mib:.2f} MiB\n"
          "Frame statistics exclude the first 30 frames of each 120-frame scene.\n"
          "Peak RSS includes startup, texture generation, screenshots and PNG encoding.\n"
          + result.stdout + result.stderr)
output.write_text(report)
print(report)
raise SystemExit(result.returncode)
