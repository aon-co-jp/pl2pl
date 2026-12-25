"""Run four generated util.rs functions together. Arguments: pl2pl rmojo."""
import os
from pathlib import Path
import subprocess
import sys
import tempfile

pl2pl, rmojo = (Path(arg).resolve() for arg in sys.argv[1:])
env = dict(os.environ, PL2PL_AUTO_UPDATE="0", RMOJO_NO_UPDATE="1",
           PL2PL_MOJO_NATIVE_IO="rmojo")
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    subprocess.run([pl2pl, "rust2mojo", "src/util.rs", "--out", root],
                   env=env, check=True, timeout=90)
    generated = (root / "util.mojo").read_text(encoding="utf8")
    (root / "check.mojo").write_text(generated + '''
def main() raises:
    var text = read("input.txt")
    var items = List[String]()
    items.append(String(line_of(text, 5)))
    items.append(text)
    write_report("out", "util", items)
''', encoding="utf8")
    (root / "input.txt").write_bytes("東\r\n京".encode())
    report = root / "out/PL2PL-REPORT.md"
    read = ["--read-file", "input.txt"]
    write = ["--write-file", str(Path("out") / "PL2PL-REPORT.md")]
    for flags in (write, read, read + write):
        result = subprocess.run([rmojo, "run", *flags, "check.mojo"],
                                cwd=root, env=env, capture_output=True, timeout=90)
        if flags != read + write:
            if (result.returncode <= 0 or b"PermissionError" not in result.stderr
                    or report.exists()):
                raise RuntimeError(result)
        else:
            if result.returncode:
                raise RuntimeError(result.stderr)
            expected = "# pl2pl レポート / report (util)\n\n項目数 / items: 2\n\n- 2\n- 東\n京\n"
            if report.read_bytes() != expected.encode():
                raise RuntimeError(report.read_bytes())
    print("RMojo util: read, line_of, write_report, write and permission checks passed")
