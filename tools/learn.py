#!/usr/bin/env python3
"""pl2pl の変換規則を自動で覚える。本物の Rust と出力が一致した候補だけを knowledge/rules.json に入れる。

  learn.py [--llm URL]      候補(rule_candidates.json)を検証して採用。--llm で候補の無い不足分を AI に聞く
  learn.py gaps レポート…    変換レポートから未対応を数えて knowledge/gaps.jsonl へ
AI や候補の Python は信用せず、使える構文と関数を絞って調べてから試す。
"""
import ast
import collections
import itertools
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parent.parent
KNOW = ROOT / "knowledge"
PL2PL = os.environ.get("PL2PL", str(ROOT / "target" / "debug" / "pl2pl"))

VALUES = {
    "Int": ["0", "1", "7", "-7", "64", "-1000001"],
    "Float": ["0.0", "0.5", "-0.5", "2.5", "-3.75", "100.0"],
    "Str": ['""', '"a"', '"hello, hello"', '"héllo"'],
}
RUST = {"Int": "i64", "Float": "f64", "Str": "&str"}
NAMES = {"abs", "len", "min", "max", "int", "float", "str", "bool", "bin", "ord", "chr", "sum", "any", "all", "range", "round", "math", "sorted", "reversed", "list", "enumerate", "zip"}
ATTRS = {"copysign", "floor", "ceil", "trunc", "inf", "nan", "isfinite", "isnan", "isinf", "hypot", "exp", "sqrt", "log", "count", "find", "rfind", "encode", "decode", "bit_length", "upper", "lower", "strip", "split", "startswith", "endswith", "replace", "isdigit", "isalpha", "isspace", "join"}
NODES = (ast.Expression, ast.BinOp, ast.UnaryOp, ast.BoolOp, ast.Compare, ast.IfExp, ast.Call, ast.Attribute, ast.Constant, ast.Name, ast.Lambda, ast.arguments, ast.arg, ast.Subscript, ast.Slice, ast.Tuple, ast.List, ast.GeneratorExp, ast.ListComp, ast.comprehension, ast.Load, ast.Store, ast.operator, ast.unaryop, ast.boolop, ast.cmpop)
KEY = re.compile(r"^(Int|Float|Str)\.([a-z_][a-z0-9_]*)\(((?:(?:Int|Float|Str)(?:,(?:Int|Float|Str))*)?)\)$")


def safe(expression):
    """規則の式が、計算と決まった関数だけでできているか。"""
    text = expression.replace("{x}", "x_")
    for n in range(3):
        text = text.replace("{a%d}" % n, "a%d_" % n)
    if len(text) > 400:
        return False
    try:
        tree = ast.parse(text, mode="eval")
    except SyntaxError:
        return False
    nodes = list(ast.walk(tree))
    local = {n.arg for n in nodes if isinstance(n, ast.arg)} | {n.id for n in nodes if isinstance(n, ast.Name) and isinstance(n.ctx, ast.Store)}
    for node in nodes:
        if not isinstance(node, NODES):
            return False
        if isinstance(node, ast.Name) and node.id not in NAMES | local | {"x_", "a0_", "a1_", "a2_"}:
            return False
        if isinstance(node, ast.Attribute) and node.attr not in ATTRS:
            return False
        if isinstance(node, ast.BinOp) and isinstance(node.op, (ast.Pow, ast.LShift)):
            return False  # 巨大な値を作れる演算は使わない
    return not any(n.startswith("__") for n in local)


def probe(key):
    """その呼び出しを端の値で試す Rust のプログラム。"""
    receiver, method, arg_types = KEY.match(key).groups()
    types = [receiver] + [t for t in arg_types.split(",") if t]
    body = []
    for i, combo in enumerate(itertools.islice(itertools.product(*(VALUES[t] for t in types)), 60)):
        lets = "".join(f"let v{n}: {RUST[t]} = {v}; " for n, (t, v) in enumerate(zip(types, combo)))
        call = f"v0.{method}({', '.join(f'v{n}' for n in range(1, len(types)))})"
        body.append(f"    {{ {lets}\n      let r = {call};\n      println!(\"{{}}\", r);\n    }}\n")
    return "fn main() {\n" + "".join(body) + "}\n"


def run(args, **kw):
    return subprocess.run(args, capture_output=True, text=True, timeout=120, **kw)


def verify(key, ret, py, work):
    work = pathlib.Path(work)
    (work / "src").mkdir(exist_ok=True)
    source = work / "src" / "main.rs"
    source.write_text(probe(key), encoding="utf-8")
    built = run(["rustc", "--edition", "2021", "-A", "warnings", str(source), "-o", str(work / "bin")])
    if built.returncode:
        return "rust-error"
    expected = run([str(work / "bin")])
    if expected.returncode:
        return "rust-panic"
    # 戻りが Option などの型は println!("{}") できないので、ここには来ない
    rules = work / "rules.json"
    rules.write_text(json.dumps([{"key": key, "ret": ret, "py": py}]), encoding="utf-8")
    out = pathlib.Path(tempfile.mkdtemp(dir=work))
    converted = run([PL2PL, "rust2py", str(work / "src"), "--out", str(out)], env={**os.environ, "PL2PL_RULES": str(rules)})
    if converted.returncode:
        return "convert-error"
    actual = run([sys.executable, "-I", str(out / "main.py")])
    return "ok" if actual.returncode == 0 and actual.stdout == expected.stdout else "differs"


def digest(pair="rust-python", limit=3):
    """知識庫の要約(未確認)。候補を考える材料にだけ使い、採否は rustc との一致で決める。"""
    rows = []
    for name in ("notes.jsonl", "notes_auto.jsonl"):
        path = KNOW / name
        if path.exists():
            rows += [json.loads(l) for l in path.read_text(encoding="utf-8").splitlines() if l.strip()]
    rows = [r for r in rows if r.get("pair") == pair]
    rows.sort(key=lambda r: (r.get("verified") is False, r.get("made", "")), reverse=True)
    return " / ".join(r.get("en") or r.get("ja", "") for r in rows[:limit])[:600]


def ask_llm(url, key):
    prompt = (f"Notes (may be wrong): {digest()}\n"
              f"Write one Python expression equivalent to the Rust method {key}. Use {{x}} for the receiver and {{a0}}, {{a1}} for the arguments. "
              "Only arithmetic, built-ins and math. Reply with the expression only.\n")
    body = json.dumps({"prompt": prompt, "max_new_tokens": 80}).encode()
    request = urllib.request.Request(url.rstrip("/") + "/aruaru_llm.Llm/GenerateQwen", body, {"content-type": "application/json"})
    with urllib.request.urlopen(request, timeout=300) as response:
        text = json.load(response)["text"]
    lines = [l.strip().strip("`") for l in text.splitlines()]
    return [l for l in lines if "{x}" in l][:3]


def learn(candidates, rules, llm=None, gaps=(), check=verify):
    known = {r["key"] for r in rules}
    wanted = {c["key"]: (c["ret"], list(c["py"])) for c in candidates}
    if llm:
        for gap in gaps:
            key = gap.get("key", "")
            if KEY.match(key) and key not in wanted:
                wanted[key] = (gap.get("ret", "Int"), [])
    log = []
    with tempfile.TemporaryDirectory() as work:
        for key, (ret, expressions) in wanted.items():
            if key in known or not KEY.match(key) or ret not in ("Int", "Float", "Bool", "Str"):
                continue
            if llm and not expressions:
                try:
                    expressions = ask_llm(llm, key)
                except Exception as error:
                    log.append((key, "llm-" + type(error).__name__))
                    continue
            for py in expressions:
                result = check(key, ret, py, work) if safe(py) else "unsafe"
                log.append((key, result))
                if result == "ok":
                    rules.append({"key": key, "ret": ret, "py": py})
                    break
    return rules, log


def gaps(reports):
    count = collections.Counter()
    for report in reports:
        for name, kind in re.findall(r"メソッド `\.(\w+)\(\)` は未対応か型が分からない\((\w+)", pathlib.Path(report).read_text(encoding="utf-8")):
            count[(kind, name)] += 1
    return [{"receiver": k, "method": m, "count": n} for (k, m), n in count.most_common()]


def read_json(path, default):
    return json.loads(path.read_text(encoding="utf-8")) if path.exists() else default


def main(argv):
    if argv[:1] == ["gaps"]:
        rows = gaps(argv[1:])
        (KNOW / "gaps.jsonl").write_text("".join(json.dumps(r) + "\n" for r in rows), encoding="utf-8")
        print(len(rows), "gaps")
        return
    llm = argv[argv.index("--llm") + 1] if "--llm" in argv else None
    if llm:  # 実モデルが未導入なら、pl2pl が空きメモリに合う物を自動で導入・選択する
        if subprocess.run([PL2PL, "llm", "setup", "--url", llm]).returncode:
            sys.exit("model setup failed")
    wanted = read_json(KNOW / "wanted_rules.json", [])
    rules, log = learn(read_json(KNOW / "rule_candidates.json", []), read_json(KNOW / "rules.json", []), llm, wanted)
    (KNOW / "rules.json").write_text(json.dumps(rules, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    for key, result in log:
        print(f"{result:12} {key}")
    print(len(rules), "rules")


if __name__ == "__main__":
    main(sys.argv[1:])
