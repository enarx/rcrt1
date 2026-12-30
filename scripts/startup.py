# SPDX-License-Identifier: Apache-2.0
"""Compare warm process launch through exit for static PIE test binaries."""

import argparse
import statistics
import subprocess
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument("binaries", nargs="+")
parser.add_argument("--runs", type=int, default=1000)
args = parser.parse_args()
if args.runs < 2:
    parser.error("--runs must be at least 2")

samples = {path: [] for path in args.binaries}
for path in samples:
    subprocess.run([path], check=True)

# Alternate order to distribute scheduler and CPU frequency changes.
for i in range(args.runs):
    for path in reversed(samples) if i % 2 else samples:
        start = time.perf_counter_ns()
        subprocess.run([path], check=True)
        samples[path].append((time.perf_counter_ns() - start) / 1000)

for path, values in samples.items():
    p95 = statistics.quantiles(values, n=100, method="inclusive")[94]
    print(f"{path}: median {statistics.median(values):.1f} µs, p95 {p95:.1f} µs")
