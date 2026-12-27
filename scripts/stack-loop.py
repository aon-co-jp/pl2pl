#!/usr/bin/env python3
"""Random GitHub system/site -> pl2pl web/php conversion into target stacks -> compile check -> record.

Usage: python -I scripts/stack-loop.py PL2PL_BIN WORKDIR [--cat cobol|perl|laravel|django|fastapi] [--n 2] [--seed N]

Categories (what is downloaded) x targets (what is generated) are measured separately.
Only fields under "measured" come from running a tool; "Mojo/RMojo run" is NOT measured here
(no Mojo toolchain is called): for rfastapi targets only Python-syntax compile of the output is checked.
Results: WORKDIR/stack-loop.jsonl rows {"table","key","value"} (aruaru-db import shape).
"""
import json, os, random, subprocess, sys, time

NL, TAB = chr(10), chr(9)
CATS = {
    "cobol":   ["language:cobol stars:>20"],
    "perl":    ["language:perl topic:mojolicious stars:>20", "language:perl topic:dancer stars:>20",
                "language:perl topic:catalyst stars:>20", "language:perl stars:>300"],
    "laravel": ["language:php topic:laravel stars:>500"],
    "django":  ["language:python topic:django stars:>500"],
    "fastapi": ["language:python topic:fastapi stars:>500"],
}
# target name -> (backend, frontend)
TARGETS = {
    "fastapi+react":          ("fastapi", "react-ts"),
    "rfastapi+reaxt(mojo)":   ("rfastapi", "react-ts"),
    "rfastapi(rmojo)":        ("rfastapi", "none"),
    "rust+axum":              ("rust-axum", "none"),
    "rust+poem":              ("rust-poem", "none"),
}


def run(cmd, cwd=None, timeout=170, env=None):
    try:
        r = subprocess.run(cmd, cwd=cwd, capture_output=True, text=True, timeout=timeout,
                           encoding="utf-8", errors="replace", env=env)
        return r.returncode, ((r.stdout or "") + (r.stderr or ""))
    except subprocess.TimeoutExpired:
        return 124, "timeout"
    except FileNotFoundError as e:
        return 127, str(e)


def pick(cat, rng):
    q = rng.choice(CATS[cat]).replace(" ", "+").replace(":>", ":%3E").replace("#", "%23")
    rc, out = run(["gh", "api", "search/repositories?q=" + q + "&sort=stars&per_page=100",
                   "--jq", ".items[]|[.full_name,.stargazers_count,.size]|@tsv"])
    if rc:
        raise SystemExit("search failed: " + out[-300:])
    rows = [l.split(TAB) for l in out.strip().splitlines() if l.count(TAB) == 2]
    rows = [r for r in rows if int(r[2]) < 100_000]
    if not rows:
        raise SystemExit("no repos for " + q)
    return rng.choice(rows)


def files(out, ext):
    return [os.path.join(d, f) for d, _, fs in os.walk(out) for f in fs if f.endswith(ext)]


def verify(target, out, cargo_dir):
    """Compile-level checks only. Returns dict of measured fields."""
    m = {"files": sum(len(fs) for _, _, fs in os.walk(out))} if os.path.isdir(out) else {"files": 0}
    py = files(out, ".py") if m["files"] else []
    m["py_files"] = len(py)
    m["tsx_files"] = len(files(out, ".tsx")) if m["files"] else 0
    m["has_package_json"] = os.path.exists(os.path.join(out, "package.json")) or bool(
        [1 for d, _, fs in os.walk(out) if "package.json" in fs]) if m["files"] else False
    if target.startswith("rust"):
        ct = [d for d, _, fs in os.walk(out) if "Cargo.toml" in fs] if m["files"] else []
        if not ct:
            m["compile"] = "no Cargo.toml"
        else:
            env = dict(os.environ, CARGO_TARGET_DIR=cargo_dir)
            rc, log = run(["cargo", "check", "--manifest-path", os.path.join(ct[0], "Cargo.toml")],
                          timeout=900, env=env)
            m["compile"] = "ok" if rc == 0 else "fail"
            m["compile_tail"] = log[-700:]
    else:
        if not py:
            m["compile"] = "no .py"
        else:
            bad = 0
            for f in py[:200]:
                rc, _ = run([sys.executable, "-I", "-m", "py_compile", f], timeout=30)
                bad += rc != 0
            m["compile"] = "ok" if bad == 0 else "fail"
            m["py_checked"], m["py_bad"] = min(len(py), 200), bad
    return m


def main(argv):
    if len(argv) < 3:
        raise SystemExit(__doc__)
    binp, work = os.path.abspath(argv[1]), os.path.abspath(argv[2])
    opt = dict(zip(argv[3::2], argv[4::2]))
    cat = opt.get("--cat", "fastapi")
    rng = random.Random(int(opt["--seed"])) if "--seed" in opt else random.Random()
    os.makedirs(work, exist_ok=True)
    cargo_dir = os.path.join(work, "cargo-target")
    seen = set()
    for _ in range(int(opt.get("--n", 2))):
        for _try in range(20):
            name, stars, kb = pick(cat, rng)
            if name not in seen:
                break
        seen.add(name)
        base = os.path.join(work, time.strftime("%Y%m%d-%H%M%S") + "-" + name.replace("/", "_"))
        os.makedirs(base)
        src = os.path.join(base, "source")
        rec = {"repo": name, "stars": int(stars), "category": cat, "targets": {}}
        rc, log = run(["git", "clone", "--depth", "1", "https://github.com/" + name, src])
        rec["clone_rc"] = rc
        if rc == 0:
            rc, sha = run(["git", "-C", src, "rev-parse", "HEAD"])
            rec["commit"] = sha.strip()
            for tname, (be, fe) in TARGETS.items():
                out = os.path.join(base, "out-" + tname.replace("+", "_").replace("(", "_").replace(")", ""))
                cmds = [("web-backend", [binp, "web", src, "--backend", be, "--frontend", fe, "--out", out])]
                tgt = {"fastapi": "fastapi", "rfastapi": "rfastapi", "rust-poem": "rust-poem"}.get(be)
                if cat == "django" and tgt:
                    cmds.append(("web-target", [binp, "web", src, "--target", tgt, "--out", out + "-t"]))
                if cat == "laravel" and be in ("fastapi", "rfastapi"):
                    cmds.append(("php-target", [binp, "php", src, "--target", be, "--out", out + "-p"]))
                res = {}
                for cname, cmd in cmds:
                    t = time.time()
                    rc, log = run(cmd, timeout=170)
                    o = cmd[cmd.index("--out") + 1]
                    r = {"convert_rc": rc, "sec": round(time.time() - t, 1), "log_tail": log[-500:]}
                    # pl2pl web exits 0 even when nothing was converted, so classify from output + files.
                    if "2poem" in log and "インストール" in log:
                        r["status"] = "missing_external_tool(2poem)"
                    elif "見つかりませんでした" in log:
                        r["status"] = "input_kind_not_supported"
                    r.update(verify(tname, o, cargo_dir) if rc == 0 else {"compile": "not converted"})
                    r.setdefault("status", "ok" if r.get("compile") == "ok" else "converted_but_" + str(r.get("compile")))
                    res[cname] = r
                rec["targets"][tname] = res
        with open(os.path.join(work, "stack-loop.jsonl"), "a", encoding="utf-8") as f:
            f.write(json.dumps({"table": "stack_loop", "key": name + "@" + rec.get("commit", "?"),
                                "value": rec}, ensure_ascii=False) + NL)
        brief = {t: {c: (v["convert_rc"], v["compile"]) for c, v in r.items()} for t, r in rec["targets"].items()}
        print(name, cat, json.dumps(brief, ensure_ascii=False), flush=True)


main(sys.argv)
