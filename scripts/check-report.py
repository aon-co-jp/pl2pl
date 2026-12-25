"""Compare report bytes from the Rust source and both generated writers."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

pl2pl, rmojo = (Path(arg).resolve() for arg in sys.argv[1:])
os.environ.update(PL2PL_AUTO_UPDATE="0", RMOJO_NO_UPDATE="1")
cases = [
    ("empty", []),
    ("日本語", ["東京 😀"]),
    ("cmd (test)", ["", "a\r\nb", "c\rd", "end\n"]),
    ("markdown", ["# heading", "* bullet", "{tag}", "[x](path)"]),
    ("count", [str(i) for i in range(12)]),
]


def quote(s):
    return json.dumps(s, ensure_ascii=False)


def run(*args):
    subprocess.run(args, cwd=work, check=True, timeout=90)


with tempfile.TemporaryDirectory() as tmp:
    work = Path(tmp)
    source = Path("src/util.rs").read_text(encoding="utf8")
    rust = ["use std::{fs,path::Path};"]
    for name in ("write", "write_report"):
        rust.append(re.search(r"pub fn " + name + r"\(.*?\n\}", source, re.S).group())
    rust.append("fn main() {")
    main = ["def main() raises:"]
    flags = []
    for i, (cmd, entries) in enumerate(cases):
        values = ", ".join(quote(s) + ".to_string()" for s in entries)
        rust.append(f'write_report(Path::new("ref/{i}"), {quote(cmd)}, &[{values}]).unwrap();')
        main.append(f"    var items{i} = List[String]()")
        for entry in entries:
            main.append(f"    items{i}.append(String({quote(entry)}))")
        main.append(f'    write_report("out/{i}", {quote(cmd)}, items{i})')
        flags.extend(["--write-file", str(Path("out") / str(i) / "PL2PL-REPORT.md")])
    (work / "ref.rs").write_text("\n".join(rust + ["}"]), encoding="utf8")
    run("rustc", "ref.rs", "-o", "reference")
    run("./reference")
    for mode in ("1", "rmojo"):
        output = work / mode
        subprocess.run([pl2pl, "rust2mojo", "src/util.rs", "--out", output],
                       env=dict(os.environ, PL2PL_MOJO_NATIVE_IO=mode), check=True)
        program = (output / "util.mojo").read_text() + "\n" + "\n".join(main) + "\n"
        (work / "check.mojo").write_text(program, encoding="utf8")
        if mode == "1":
            run("mojo", "run", "check.mojo")
        else:
            denied = subprocess.run([rmojo, "run", "check.mojo"], cwd=work,
                                    capture_output=True, timeout=90)
            assert denied.returncode > 0 and b"PermissionError" in denied.stderr
            assert not (work / "out/0/PL2PL-REPORT.md").exists()
            run(rmojo, "run", *flags, "check.mojo")
        for i in range(len(cases)):
            rel = f"{i}/PL2PL-REPORT.md"
            actual = work / "out" / rel
            assert actual.read_bytes() == (work / "ref" / rel).read_bytes(), (mode, i)
            actual.unlink()
        print(mode, "matched", len(cases), "Rust reports")
