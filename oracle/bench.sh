#!/usr/bin/env bash
# Runs the encode/render benchmark matrix interleaved over rounds, and writes
# oracle/BASELINE.md. Build the binaries first (in Docker):
#   oracle:        cargo build --release --bin bench
#   oracle/bench-nostd: cargo build --release   (Rust 1.88, no std feature)
#   oracle/bench-qrgen: cargo build --release   (Rust 1.89, qrcode-generator 6.1.2)
#
# Optional extras with the same output format:
#   BENCH_EXTRA="blood=/path/to/conform.bin"
#   called as: conform.bin <case>[-mask0] <iterations>
#   printing:  blood <case> <iterations> <total-ns> <check>
#
# Chunked runs (to keep each run short):
#   BENCH_STATE=/cache/state.json BENCH_ROUNDS=5 ... ./bench.sh   # repeat 3x
#   BENCH_STATE=/cache/state.json BENCH_ROUNDS=5 BENCH_WRITE=1 ... ./bench.sh
set -euo pipefail
here=$(cd "$(dirname "$0")" && pwd)
BENCH_HERE="$here" python3 - <<'PY'
import json, math, os, shutil, statistics, subprocess, sys

here = os.environ["BENCH_HERE"]

def env_or(name, default):
    return os.environ.get(name, default)

main_bin = env_or("BENCH_BIN", os.path.join(here, "target/release/bench"))
nostd_bin = env_or("BENCH_NOSTD_BIN", os.path.join(here, "bench-nostd/target/release/bench-nostd"))
qrgen_bin = env_or("BENCH_QRGEN_BIN", os.path.join(here, "bench-qrgen/target/release/bench-qrgen"))
out_path = env_or("BENCH_OUT", os.path.join(here, "BASELINE.md"))
state_path = os.environ.get("BENCH_STATE")
rounds_to_run = int(env_or("BENCH_ROUNDS", "15"))
min_rounds = int(env_or("BENCH_MIN_ROUNDS", "15"))
target_ns = int(env_or("BENCH_TARGET_NS", "20000000"))
run_timeout = float(env_or("BENCH_TIMEOUT", "120"))
probe_iters = int(env_or("BENCH_PROBE_ITERS", "20"))
write_now = (not state_path) or env_or("BENCH_WRITE", "0") == "1"

for label, path in [("main bench", main_bin), ("bench-nostd", nostd_bin), ("bench-qrgen", qrgen_bin)]:
    if not os.path.isfile(path) or not os.access(path, os.X_OK):
        raise SystemExit(f"bench.sh: missing executable {label}: {path}")

base_cases = ["v1", "v3", "v10", "v25", "v40", "full-v40", "payload", "numeric", "alphanumeric"]
encode_cases = []
for c in base_cases:
    encode_cases.append(c)
    encode_cases.append(c + "-mask0")
render_cases = []
for v in (3, 10, 40):
    render_cases += [f"render-svg-square-v{v}", f"render-svg-rounded-v{v}", f"render-terminal-v{v}"]
render_cases += ["render-png-v3", "render-png-v40", "render-pixmap-v3", "render-pixmap-v40"]

# crate -> (binary, kind, supports)
crates = {}
def add_crate(name, binary, kind, cases):
    crates[name] = {"bin": binary, "kind": kind, "cases": cases}

all_mask_cases = encode_cases
no_mask_cases = base_cases
add_crate("fast_qr", main_bin, "main", encode_cases + render_cases)
add_crate("qrcode", main_bin, "main", no_mask_cases)
add_crate("qrcode2", main_bin, "main", no_mask_cases)
add_crate("qr_code", main_bin, "main", no_mask_cases)
add_crate("qrcodegen", main_bin, "main", all_mask_cases)
add_crate("qrcode-rs", main_bin, "main", no_mask_cases)
add_crate("qrcode-rs-nostd", nostd_bin, "nostd", no_mask_cases)
add_crate("qrcodegen-no-heap", main_bin, "main", all_mask_cases)
add_crate("qrcode-generator", qrgen_bin, "qrgen", all_mask_cases)
add_crate("rxing", main_bin, "main", all_mask_cases)

extras = []
for spec in env_or("BENCH_EXTRA", "").split():
    if not spec:
        continue
    if "=" not in spec:
        raise SystemExit(f"bench.sh: bad BENCH_EXTRA item {spec!r}, expected name=/path")
    name, path = spec.split("=", 1)
    if not os.path.isfile(path) or not os.access(path, os.X_OK):
        raise SystemExit(f"bench.sh: missing extra executable {name}: {path}")
    extras.append({"name": name, "bin": path, "kind": "extra", "cases": None})

CPU = int(env_or("BENCH_CPU", sorted(os.sched_getaffinity(0))[0]))
pin_prefix = ["taskset", "-c", str(CPU)] if shutil.which("taskset") else []

def run_cmd(argv, timeout):
    try:
        p = subprocess.run(pin_prefix + argv, capture_output=True, text=True, timeout=timeout)
    except subprocess.TimeoutExpired:
        raise RuntimeError(f"timed out after {timeout}s: {' '.join(argv)}")
    return p

def run_bench(kind, binary, name, case, iters, timeout):
    if kind == "main":
        argv = [binary, name, case, str(iters)]
    elif kind in ("nostd", "qrgen"):
        argv = [binary, case, str(iters)]
    elif kind == "extra":
        argv = [binary, case, str(iters)]
    else:
        raise AssertionError(kind)
    p = run_cmd(argv, timeout)
    return p

def parse_output(kind, name, case, iters, stdout):
    parts = stdout.strip().split()
    if kind == "extra":
        if len(parts) != 5:
            raise RuntimeError(f"bad extra output for {name} {case}: {stdout!r}")
        if parts[0] != name or parts[1] != case or int(parts[2]) != iters:
            raise RuntimeError(f"extra output mismatch for {name} {case}: {stdout!r}")
        total_ns = int(parts[3])
        return (total_ns / iters, None, None)
    if len(parts) != 6:
        raise RuntimeError(f"bad bench output for {name} {case}: {stdout!r}")
    if parts[0] != name or parts[1] != case or int(parts[2]) != iters:
        raise RuntimeError(f"bench output mismatch for {name} {case}: {stdout!r}")
    total_ns = int(parts[3])
    allocations = int(parts[4])
    allocated_bytes = int(parts[5])
    return (total_ns / iters, allocations / iters, allocated_bytes / iters)

def sample_once(entry, name, case, iters):
    p = run_bench(entry["kind"], entry["bin"], name, case, iters, run_timeout)
    if p.returncode == 2:
        return None
    if p.returncode != 0:
        raise RuntimeError(
            f"{name} {case} failed rc={p.returncode}: {p.stderr.strip()}"
        )
    return parse_output(entry["kind"], name, case, iters, p.stdout)

def all_entries():
    for name, entry in crates.items():
        yield (name, entry)
    for i, entry in enumerate(extras):
        yield (entry["name"], entry)

def load_state():
    if state_path and os.path.exists(state_path):
        with open(state_path) as f:
            return json.load(f)
    return None

def save_state(state):
    if state_path:
        tmp = state_path + ".tmp"
        with open(tmp, "w") as f:
            json.dump(state, f, indent=1, sort_keys=True)
        os.replace(tmp, state_path)

state = load_state()
if state is None:
    state = {
        "config": {
            "target_ns": target_ns,
            "probe_iters": probe_iters,
            "timeout": run_timeout,
            "cpu": CPU,
            "extras": extras,
        },
        "iters": {},
        "unsupported": [],
        "samples": {},
        "rounds_done": 0,
    }
    # Calibrate fixed iteration counts and discover unsupported extra cases.
    pairs = []
    for name, entry in all_entries():
        for case in encode_cases + render_cases:
            if entry["kind"] == "extra":
                if case not in encode_cases:
                    continue
            elif case not in entry["cases"]:
                continue
            pairs.append((name, entry, case))
    for name, entry, case in pairs:
        if entry["cases"] is not None and case not in entry["cases"]:
            continue
        probes = []
        supported = True
        for _ in range(3):
            r = sample_once(entry, name, case, probe_iters)
            if r is None:
                supported = False
                break
            probes.append(r[0])
        key = f"{case}\x1f{name}"
        if not supported:
            state["unsupported"].append(key)
            sys.stderr.write(f"unsupported {name} {case} (exit 2)\n")
            continue
        ns_per = max(statistics.median(probes), 1.0)
        # Factor 1.25 margin so every timed sample is >= 20 ms (and >= 20 iterations).
        n = max(20, int(math.ceil(target_ns * 1.25 / ns_per)))
        state["iters"][key] = n
        sys.stderr.write(f"calibrated {name} {case}: {ns_per:.1f} ns/iter -> {n} iters\n")
    save_state(state)

unsupported = set(state["unsupported"])
iters = state["iters"]
samples = state["samples"]
rounds_done = state["rounds_done"]

def pair_key(case, name):
    return f"{case}\x1f{name}"

for rnd in range(rounds_done, rounds_done + rounds_to_run):
    for ci, case in enumerate(encode_cases + render_cases):
        eligible = []
        for name, entry in all_entries():
            if entry["kind"] == "extra":
                if case not in encode_cases:
                    continue
            elif case not in entry["cases"]:
                continue
            key = pair_key(case, name)
            if key not in iters or key in unsupported:
                continue
            eligible.append((name, entry))
        if not eligible:
            continue
        shift = (rnd + ci) % len(eligible)
        order = eligible[shift:] + eligible[:shift]
        for name, entry in order:
            n = iters[pair_key(case, name)]
            if entry["kind"] == "extra":
                # conform has no internal warmup; one discarded call with the same
                # iteration count warms caches before the timed call.
                w = run_bench(entry["kind"], entry["bin"], name, case, n, run_timeout)
                if w.returncode == 2:
                    continue
                if w.returncode != 0:
                    raise RuntimeError(f"extra warmup failed {name} {case}: {w.stderr.strip()}")
            r = sample_once(entry, name, case, n)
            if r is None:
                continue
            ns_per, allocs, bytes_ = r
            samples.setdefault(pair_key(case, name), []).append([ns_per, allocs, bytes_])
    sys.stderr.write(f"finished round {rnd + 1}/{rounds_done + rounds_to_run} (completed {rnd + 1})\n")

state["rounds_done"] = rounds_done + rounds_to_run
save_state(state)

if not write_now:
    print(f"accumulated {state['rounds_done']} rounds in {state_path}")
    raise SystemExit(0)

if state["rounds_done"] < min_rounds:
    raise SystemExit(
        f"bench.sh: only {state['rounds_done']} rounds accumulated, need at least {min_rounds}"
    )

# Build markdown report.
all_cases = encode_cases + render_cases
results = {}
for key, vals in samples.items():
    case, name = key.split("\x1f")
    ns_list = [v[0] for v in vals]
    al_list = [v[1] for v in vals if v[1] is not None]
    by_list = [v[2] for v in vals if v[2] is not None]
    results[(case, name)] = {
        "n": len(vals),
        "median": statistics.median(ns_list),
        "min": min(ns_list),
        "max": max(ns_list),
        "allocs": statistics.median(al_list) if al_list else None,
        "bytes": statistics.median(by_list) if by_list else None,
    }

lines = []
lines.append("# Baseline (provisional)")
lines.append("")
lines.append("Generated by `oracle/bench.sh`. The machine is shared and was not idle when")
lines.append("this ran, so treat these timings as provisional.")
lines.append("")
lines.append(f"- rounds: {state['rounds_done']} interleaved rounds (crate and case order rotated each round)")
lines.append(f"- CPU affinity: pinned to one core (`taskset -c {CPU}`)")
lines.append(f"- per-sample timeout: {run_timeout:g} s")
lines.append(f"- per-sample warmup: each Rust bench binary runs the operation for at least 20 iterations AND at least 20 ms before resetting counters and timing")
lines.append(f"- iteration rule: calibrated so each timed sample has >= 20 iterations and >= {target_ns/1e6:g} ms of work (1.25x safety margin); iteration count fixed per (crate, case) across rounds")
lines.append("- values are medians over rounds of per-iteration ns, allocation calls and allocated bytes; min/max/spread are over the per-round samples")
lines.append("- counting global allocator: counts alloc, alloc_zeroed and realloc; bytes = requested layout size (new_size for realloc)")
lines.append("- all encode cases at ECL M; `-mask0` forces mask 0; automatic cases use each crate's own automatic mask")
lines.append("- inputs: 13 bytes `fast_qr bench` for v1/v3/v10/v25/v40 (forced version); 2300 x 'a' for full-v40 (auto version 40);")
lines.append("  first fixed payload for payload (version 3 at ECL M); 1000 digits `1234567890` repeated for numeric (version 16);")
lines.append("  1000 x `ALPHANUMERIC` prefix for alphanumeric (version 21); payload/numeric/alphanumeric/full-v40 use automatic version and mode")
lines.append("- timed region starts from the raw input byte slice for every crate: fast_qr constructs its owned `QRBuilder` inside,")
lines.append("  qrcodegen calls `make_segments` inside, and text-taking crates convert the raw bytes inside. Render cases build the QRCode before timing.")
lines.append("- before timing, every Rust bench result is decoded once with rqrr and checks version, ECL M, and mask")
lines.append("  (forced mask must be 0; automatic masks may legitimately differ between implementations and are checked to be 0..7).")
lines.append("- qrcode-rs-nostd is a separate binary built with qrcode-rs default-features=false (no `std` feature); qrcode-rs has feature `std`.")
lines.append("- qrcode-generator is 6.1.2 (default-features=false, features=[\"qr\"], built with rust:1.89-slim), boost_error_correction(false);")
lines.append("  previous 5.0.0 wrapper was removed. qrcodegen-no-heap is 1.8.1; rxing is 0.9.4 (encoders,qrcode,encoding_rs).")
lines.append("- qrcode/qrcode2/qr_code/qrcode-rs have no high-level forced-mask entry point and support no `-mask0` cases;")
lines.append("  unsupported combinations exit 2 in the bench binaries.")
if extras:
    names = ", ".join(e["name"] for e in extras)
    lines.append(f"- BENCH_EXTRA included in the same rotation: {names}. Extra commands report only total ns (allocs/bytes shown as `-`);")
    lines.append("  each timed extra sample is preceded by one discarded warmup call with the same iteration count.")
lines.append("")

def write_case_table(case, title_level=3):
    present = []
    for name, _entry in all_entries():
        if (case, name) in results:
            present.append(name)
    if not present:
        return
    present.sort(key=lambda n: results[(case, n)]["median"])
    lines.append(f"{'#' * title_level} {case}")
    lines.append("")
    lines.append("| crate | median ns/op | min ns/op | max ns/op | spread ns | allocs/op | bytes/op |")
    lines.append("|---|---:|---:|---:|---:|---:|---:|")
    for name in present:
        r = results[(case, name)]
        allocs = "-" if r["allocs"] is None else f"{r['allocs']:.2f}"
        bytes_ = "-" if r["bytes"] is None else f"{r['bytes']:.1f}"
        lines.append(
            f"| {name} | {r['median']:.1f} | {r['min']:.1f} | {r['max']:.1f} | "
            f"{r['max'] - r['min']:.1f} | {allocs} | {bytes_} |"
        )
    lines.append("")

lines.append("## Encode cases")
lines.append("")
for case in encode_cases:
    write_case_table(case)

lines.append("## Render cases (fast_qr only)")
lines.append("")
lines.append("| case | median ns/op | min ns/op | max ns/op | spread ns | allocs/op | bytes/op |")
lines.append("|---|---:|---:|---:|---:|---:|---:|")
for case in render_cases:
    if (case, "fast_qr") not in results:
        continue
    r = results[(case, "fast_qr")]
    allocs = "-" if r["allocs"] is None else f"{r['allocs']:.2f}"
    bytes_ = "-" if r["bytes"] is None else f"{r['bytes']:.1f}"
    lines.append(
        f"| {case} | {r['median']:.1f} | {r['min']:.1f} | {r['max']:.1f} | "
        f"{r['max'] - r['min']:.1f} | {allocs} | {bytes_} |"
    )
lines.append("")

lines.append("## Environment")
lines.append("")
lines.append("```")
for cmd in [["uname", "-a"], ["nproc"], ["sh", "-c", "cat /proc/loadavg"],
            ["sh", "-c", "rustc --version 2>/dev/null || true"]]:
    try:
        lines.append(subprocess.check_output(cmd, text=True).strip())
    except Exception:
        pass
lines.append(f"pinned_cpu={CPU}")
lines.append("```")
lines.append("")

with open(out_path, "w") as f:
    f.write("\n".join(lines))
print(f"wrote {out_path} ({len(results)} crate-case pairs, {state['rounds_done']} rounds)")
PY
