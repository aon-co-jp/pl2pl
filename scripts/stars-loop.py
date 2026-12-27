#!/usr/bin/env python3
"""Random high-star GitHub repo -> pl2pl conversion -> check -> record.

Usage: python3 -I scripts/stars-loop.py PL2PL_BIN WORKDIR [--lang python] [--top 100] [--n 1] [--seed N]

Each run uses fresh directories under WORKDIR (never reused or deleted).
Results are appended to WORKDIR/stars-loop.jsonl as {"table","key","value"}
rows, the same shape pl2pl's aruaru-db `save` uses, so they can be imported
into aruaru-db. Proposals and measured results are kept separate: only the
fields under "measured" come from running a tool.
"""
import json, os, random, subprocess, sys, time

CONV = {"python": "py2rust", "c": "c2rust", "go": "go2rust", "c#": "cs2rust",
        "javascript": "js2rust", "fortran": "f2rust"}


SLOW_SEC = 60  # a step slower than this is flagged so the run moves to the local PC


def run(cmd, cwd=None, timeout=170):
    try:
        r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout,
                           encoding="utf-8", errors="replace")
        return r.returncode, ((r.stdout or "") + (r.stderr or ""))[-1500:]
    except subprocess.TimeoutExpired:
        return 124, "timeout"


def pick(lang, top, rng):
    q = f"language:{lang.replace('#', '%23')}+stars:%3E1000"
    rc, out = run(["gh", "api", f"search/repositories?q={q}&sort=stars&per_page={min(top,100)}",
                   "--jq", ".items[]|[.full_name,.stargazers_count,.size]|@tsv"])
    if rc:
        raise SystemExit("search failed: " + out)
    rows = [l.split("\t") for l in out.strip().splitlines() if l.count("\t") == 2]
    rows = [r for r in rows if int(r[2]) < 200_000]  # KB; skip huge repos
    return rng.choice(rows)


def main(argv):
    if len(argv) < 3:
        raise SystemExit(__doc__)
    binp, work = os.path.abspath(argv[1]), os.path.abspath(argv[2])
    opt = dict(zip(argv[3::2], argv[4::2]))
    lang = opt.get("--lang", "python")
    conv = CONV[lang.lower()]
    rng = random.Random(int(opt["--seed"])) if "--seed" in opt else random.Random()
    os.makedirs(work, exist_ok=True)
    seen = set()
    for _ in range(int(opt.get("--n", 1))):
        for _try in range(20):
            name, stars, kb = pick(lang, int(opt.get("--top", 100)), rng)
            if name not in seen:
                break
        seen.add(name)
        stamp = time.strftime("%Y%m%d-%H%M%S")
        base = os.path.join(work, f"{stamp}-{name.replace('/', '_')}")
        os.makedirs(base)
        src, out = os.path.join(base, "source"), os.path.join(base, "out")
        rec = {"repo": name, "stars": int(stars), "lang": lang, "converter": conv,
               "measured": {}}
        rc, log = run(["git", "clone", "--depth", "1", f"https://github.com/{name}", src], timeout=170)
        rec["measured"]["clone_rc"] = rc
        if rc == 0:
            rc, sha = run(["git", "-C", src, "rev-parse", "HEAD"])
            rec["commit"] = sha.strip()
            t = time.time()
            rc, log = run([binp, conv, src, "--out", out])
            rec["slow"] = (time.time() - t) > SLOW_SEC
            rec["measured"].update(convert_rc=rc, convert_sec=round(time.time() - t, 2),
                                   todo_lines=log.count("TODO"), log_tail=log[-600:])
            # Compiler check is separate from conversion (see AGENTS.md).
            if os.path.exists(os.path.join(out, "Cargo.toml")):
                rc, log = run(["cargo", "check", "--offline", "--manifest-path",
                               os.path.join(out, "Cargo.toml")])
                rec["measured"].update(cargo_check_rc=rc, cargo_log_tail=log[-600:])
            else:
                rec["measured"]["cargo_check_rc"] = "no Cargo.toml"
            # Per-file compile check: converters emit loose .rs files, so count how many
            # compile on their own (rustc, metadata only). 0 .rs files = nothing converted.
            rs = sorted(os.path.join(d, f) for d, _, fs in os.walk(out) for f in fs if f.endswith(".rs"))
            rec["measured"]["rs_files"] = len(rs)
            ok = bad = 0
            for f in rs[:40]:
                r, _ = run(["rustc", "--edition", "2021", "--crate-type", "lib", "--emit=metadata",
                            "--out-dir", os.path.join(base, "chk"), f], timeout=60)
                ok, bad = (ok + 1, bad) if r == 0 else (ok, bad + 1)
            rec["measured"].update(rustc_checked=ok + bad, rustc_ok=ok)
        if rec.get("slow"):
            print("HANDOFF_LOCAL: slow on cloud; rerun this repo and commit on the local PC:", name)
        with open(os.path.join(work, "stars-loop.jsonl"), "a", encoding="utf-8") as f:
            f.write(json.dumps({"table": "stars_loop", "key": f"{name}@{rec.get('commit','?')}",
                                "value": rec}, ensure_ascii=False) + "\n")
        print(json.dumps({k: rec[k] for k in ("repo", "stars", "converter")}),
              {k: v for k, v in rec["measured"].items() if not k.endswith("tail")})


main(sys.argv)
