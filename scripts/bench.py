#!/usr/bin/env python3
"""Reproducible synthetic benchmark harness for greenharvest."""
import argparse, json, pathlib, shutil, statistics, subprocess, tempfile, time

def median_ms(fn, repeats=5):
    fn()
    samples = []
    for _ in range(repeats):
        t0 = time.perf_counter()
        fn()
        samples.append((time.perf_counter() - t0) * 1000.0)
    return statistics.median(samples)

def main():
    ap = argparse.ArgumentParser(description="Run synthetic greenharvest benchmarks")
    ap.add_argument("--bin", default="target/release/greenharvest", help="Path to greenharvest binary")
    args = ap.parse_args()
    bin_path = str(pathlib.Path(args.bin).resolve())

    print("| Workload | plan (ms) | validate-report (ms) |")
    print("| --- | ---: | ---: |")
    with tempfile.TemporaryDirectory() as tmp:
        tdir = pathlib.Path(tmp)
        for n_tests, n_defects in [(100, 50), (1000, 400), (5000, 1500)]:
            rec = tdir / f"rec-{n_tests}.json"
            out = tdir / f"out-{n_tests}"
            tests = []
            for i in range(n_tests):
                caught = [f"d-{(i * 3 + k) % n_defects:04d}" for k in range((i % 4) + 1)]
                if i < n_defects:
                    caught.append(f"d-{i:04d}")
                tests.append({
                    "name": f"suite/mod_{i // 25:03d}.py::case_{i:05d}",
                    "runtime_ms": 10 + (i % 250),
                    "caught": sorted(set(caught)),
                })
            rec.write_text(json.dumps({"format": "greenharvest-records/1", "suite": "synthetic-bench", "tests": tests}), encoding="utf-8")
            budget = str(sum(t["runtime_ms"] for t in tests) // 2)

            def do_plan():
                shutil.rmtree(out, ignore_errors=True)
                out.mkdir(parents=True, exist_ok=True)
                subprocess.run([bin_path, "plan", str(rec), "--budget-ms", budget, "--out-dir", str(out)], check=True, capture_output=True)

            p_ms = median_ms(do_plan)
            v_ms = median_ms(lambda: subprocess.run([bin_path, "validate-report", str(rec), str(out / "report.json")], check=True, capture_output=True))
            print(f"| {n_tests} tests / {n_defects} defects | {p_ms:.2f} | {v_ms:.2f} |")

if __name__ == "__main__":
    main()
