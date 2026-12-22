"""Compare generated util.mojo with the original Rust files() on Linux."""
import re
import subprocess
import sys
import tempfile
from pathlib import Path

source = Path("src/util.rs").read_text()
generated = Path(sys.argv[1]).read_text()
if generated.count("def files(") != 1:
    raise RuntimeError("expected exactly one generated files()")
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    (root / "Cargo.toml").write_text(
        '[package]\nname="checkfiles"\nversion="0.1.0"\nedition="2021"\n'
        '[dependencies]\nwalkdir="2"\n')
    (root / "src").mkdir()
    excluded = "target .git node_modules build __pycache__ venv .venv site-packages".split()
    for name in ["a.rs", "a/z.RS", "a/b/c.rs", "space x.txt", ".rs", "empty",
                 "test.Rs", "z.txt"] + [d + "/bad.rs" for d in excluded]:
        path = root / "data" / name
        path.parent.mkdir(parents=True, exist_ok=True)
        path.touch()
    (root / "data/link").symlink_to("a")
    (root / "data/link.rs").symlink_to("a.rs")
    (root / "data/broken").symlink_to("missing")
    (root / "data/a/loop").symlink_to("..")
    rust = ["use std::path::{Path,PathBuf};",
            re.search(r"pub fn files\(.*?\n}", source, re.S).group(), "fn main() {"]
    mojo = [generated, "def main() raises:"]
    cases = [("data", "rs"), ("data/", "txt"), ("data", ""), ("missing", "rs"),
             ("data/target", "rs"), ("data/z.txt", "rs"), ("data", "RS"),
             ("data/link", "rs"), ("data/link.rs", "txt"), ("data/broken", "rs")]
    for i, (path, ext) in enumerate(cases):
        rust.append(f'println!("case {i}"); for (p,r) in files(Path::new("{path}"), &["{ext}"]) '
                    '{println!("{}|{}",p.display(),r.display());}')
        mojo.extend([f'    print("case {i}")',
                     f'    for pair in files("{path}", ["{ext}"]):',
                     '        print(pair[0] + "|" + pair[1])'])
    (root / "src/main.rs").write_text("\n".join(rust + ["}"]))
    (root / "check.mojo").write_text("\n".join(mojo) + "\n")
    expected = subprocess.check_output(["cargo", "run", "--offline", "--quiet"], cwd=root)
    baseline = b"case 0\ndata/a/b/c.rs|a/b/c.rs\ndata/a/z.RS|a/z.RS\ndata/a.rs|a.rs\ndata/test.Rs|test.Rs\ncase 1\n"
    if not expected.startswith(baseline):
        raise RuntimeError(f"unexpected Rust traversal: {expected!r}")
    actual = subprocess.check_output(["mojo", "run", "check.mojo"], cwd=root)
    if actual != expected:
        raise RuntimeError(f"{expected=}\n{actual=}")
    print(f"Mojo files matched Rust on {len(cases)} cases")
