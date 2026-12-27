#!/usr/bin/env python3
"""Random GitHub COBOL repo -> pl2pl web (several backends) -> build check -> record.

Usage: python -I scripts/cobol-loop.py PL2PL_BIN WORKDIR [--n 3] [--seed N] [--top 100]
       [--backends rust-axum,rust-poem,fastapi,rfastapi,rpoem]

Each run uses fresh directories under WORKDIR (never reused or deleted).
Rows go to WORKDIR/cobol-loop.jsonl (utf-8), shaped like stars-loop.py rows.
Only fields under "measured" come from running a tool. Backends that pl2pl
does not offer for COBOL (Mojo + RFastAPI, RMojo + RFastAPI) are recorded as
"unsupported", never as passed.
"""
import json, os, random, shutil, subprocess, sys, time

DEFAULT_BACKENDS = ["rust-axum", "rust-poem", "fastapi", "rfastapi", "rpoem"]
UNSUPPORTED = ["mojo+rfastapi", "rmojo+rfastapi"]  # no COBOL route in pl2pl yet
COBOL_EXT = (".cbl", ".cob", ".cobol", ".cpy")


def run(cmd, cwd=None, timeout=170, env=None):
    t = time.time()
    try:
        r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout,
                           encoding="utf-8", errors="replace", env=env)
        return r.returncode, ((r.stdout or "") + (r.stderr or ""))[-1200:], round(time.time() - t, 1)
    except subprocess.TimeoutExpired:
        return 124, "timeout", round(time.time() - t, 1)
    except FileNotFoundError as e:
        return 127, f"missing tool: {e}", 0.0


def pick(top, rng, seen):
    q = "language:COBOL+stars:%3E5"
    rc, out, _ = run(["gh", "api", f"search/repositories?q={q}&sort=stars&per_page={min(top, 100)}",
                      "--jq", ".items[]|[.full_name,.stargazers_count,.size]|@tsv"])
    if rc:
        raise SystemExit("search failed: " + out)
    rows = [l.split("\t") for l in out.strip().splitlines() if l.count("\t") == 2]
    rows = [r for r in rows if int(r[2]) < 100_000 and r[0] not in seen]
    if not rows:
        raise SystemExit("no candidate repo left")
    return rng.choice(rows)


def count_cobol(d):
    n = 0
    for root, dirs, files in os.walk(d):
        dirs[:] = [x for x in dirs if x != ".git"]
        n += sum(1 for f in files if f.lower().endswith(COBOL_EXT))
    return n


def check_built(backend, out):
    """Build/syntax check of the generated project. Returns (state, tail, sec)."""
    cobol_out = os.path.join(out, "cobol")
    base = cobol_out if os.path.isdir(cobol_out) else out
    if os.path.exists(os.path.join(base, "Cargo.toml")):
        env = dict(os.environ, CARGO_TARGET_DIR=os.path.join(out, "_target"))
        rc, tail, sec = run(["cargo", "check", "--quiet"], cwd=base, timeout=900, env=env)
        return ("ok" if rc == 0 else "fail"), tail, sec
    pys = [os.path.join(r, f) for r, _, fs in os.walk(base) for f in fs if f.endswith(".py")]
    if pys:
        rc, tail, sec = run([sys.executable, "-I", "-m", "py_compile"] + pys[:200], timeout=120)
        return ("ok" if rc == 0 else "fail"), tail, sec
    return "no-project", "", 0.0


def main():
    a = sys.argv[1:]
    pl2pl, work = a[0], a[1]
    opt = lambda k, d: a[a.index(k) + 1] if k in a else d
    n, top = int(opt("--n", "3")), int(opt("--top", "100"))
    seed = int(opt("--seed", str(int(time.time()))))
    backends = opt("--backends", ",".join(DEFAULT_BACKENDS)).split(",")
    rng = random.Random(seed)
    os.makedirs(work, exist_ok=True)
    jl = os.path.join(work, "cobol-loop.jsonl")
    stamp = time.strftime("%Y%m%d-%H%M%S")
    seen = set()
    for _ in range(n):
        name, stars, size = pick(top, rng, seen)
        seen.add(name)
        base = os.path.join(work, f"{stamp}-{name.replace('/', '_')}")
        src = os.path.join(base, "src")
        os.makedirs(base, exist_ok=True)
        rc, tail, sec = run(["git", "clone", "--depth", "1", "-q", f"https://github.com/{name}.git", src], timeout=300)
        row = {"repo": name, "stars": int(stars), "clone_rc": rc, "backends": {}}
        if rc == 0:
            row["cobol_files"] = count_cobol(src)
            for b in backends:
                out = os.path.join(base, f"out-{b}")
                crc, ctail, csec = run([pl2pl, "web", src, "--backend", b, "--out", out], timeout=170)
                state, btail, bsec = ("skipped", "", 0.0)
                if crc == 0:
                    state, btail, bsec = check_built(b, out)
                row["backends"][b] = {"convert_rc": crc, "convert_sec": csec, "check": state,
                                      "check_sec": bsec, "tail": (btail or ctail)[-300:]}
            for u in UNSUPPORTED:
                row["backends"][u] = {"check": "unsupported"}
        with open(jl, "a", encoding="utf-8") as f:
            f.write(json.dumps({"table": "cobol_loop", "key": f"{stamp}/{name}", "value": row,
                                "measured": True}, ensure_ascii=False) + "\n")
        print(name, {b: v.get("check") for b, v in row["backends"].items()}, flush=True)


if __name__ == "__main__":
    main()
