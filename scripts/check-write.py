"""Compare generated writers to src/util.rs. Run from the repo root."""
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile

pl2pl, rmojo = map(lambda name: str(Path(name).resolve()), sys.argv[1:])
os.environ.update(PL2PL_AUTO_UPDATE="0", RMOJO_NO_UPDATE="1")
cases = [
    ("empty", ""), ("nested/sub/file", "a\r\nb\rc\n"),
    ("space name", "東京😀\r\n"), ("zero", "a\0b"),
    ("overwrite", "old value"), ("overwrite", "x"),
    ("nested/other", "\r\r\n\n"),
]


def run(*args, error=None):
    result = subprocess.run(args, cwd=w, capture_output=True, timeout=90)
    if error is None:
        if result.returncode:
            raise AssertionError((args, result.stderr))
    elif result.returncode <= 0 or error not in result.stderr:
        raise AssertionError((args, result.returncode, result.stderr))


def calls(base):
    for rel, text in cases:
        yield "write(" + ", ".join(json.dumps(x, ensure_ascii=False).replace(
            r"\u0000", r"\x00") for x in (str(w / base), rel, text)) + ")"


with tempfile.TemporaryDirectory() as tmp:
    w = Path(tmp)
    rust = re.search(r"pub fn write\(.*?\n\}", Path("src/util.rs").read_text(), re.S).group()
    ref = ["use std::{fs,path::Path};", rust, "fn main() {"]
    ref.extend('write(Path::new("ref"), Path::new(' + json.dumps(rel) + '), '
               + json.dumps(text, ensure_ascii=False).replace(r"\u0000", r"\x00")
               + ').unwrap();' for rel, text in cases)
    (w / "blocked").write_text("keep")
    ref.append('assert!(write(Path::new("blocked"), Path::new("file"), "x").is_err());')
    (w / "ref.rs").write_text("\n".join(ref + ["}"]))
    run("rustc", "ref.rs", "-o", "reference")
    run("./reference")
    for mode in ("1", "rmojo"):
        out = w / mode
        subprocess.run([pl2pl, "rust2mojo", "src/util.rs", "--out", out],
                       env=dict(os.environ, PL2PL_MOJO_NATIVE_IO=mode), check=True)
        code = (out / "util.mojo").read_text() + "\ndef main() raises:\n"
        (w / "test.mojo").write_text(code + "".join("    " + c + "\n" for c in calls(mode)))
        if mode == "1":
            run("mojo", "run", "test.mojo")
            (w / "fail.mojo").write_text(code + '    write("blocked", "file", "x")\n')
            run("mojo", "run", "fail.mojo", error=b"")
        else:
            flags = []
            for rel, _ in cases:
                flags.extend(["--write-file", str(out / rel)])
            run(rmojo, "run", "test.mojo", error=b"PermissionError")
            assert not (out / "empty").exists()
            run(rmojo, "run", *flags, "test.mojo")
        for rel, _ in cases:
            assert (out / rel).read_bytes() == (w / "ref" / rel).read_bytes(), rel
        print(mode, "matched", len(cases), "writes")
    assert (w / "blocked").read_text() == "keep"
    (w / "test.mojo").write_text(code + '    write("blocked", "file", "x")\n')
    run(rmojo, "run", "--write-file", "blocked/file", "test.mojo", error=b"IOError")
    (w / "test.mojo").write_text(code + '    write("rmojo", "../blocked", "x")\n')
    run(rmojo, "run", "--write-file", "rmojo/file", "test.mojo", error=b"PermissionError")
    assert (w / "blocked").read_text() == "keep"
    (w / "test.mojo").write_text(code + '    write("mixed", "copy", read("blocked"))\n')
    run(rmojo, "run", "--read-file", "blocked", "--write-file", "mixed/copy", "test.mojo")
    assert (w / "mixed/copy").read_text() == "keep"
    print("RMojo rejected missing permission, invalid parent and unlisted path")
