"""Time generated Mojo files() against the original Rust files() on Linux (release builds)."""
import re
import statistics
import subprocess
import sys
import tempfile
import time
from pathlib import Path

source = Path("src/util.rs").read_text()
generated = Path(sys.argv[1]).read_text()
body = re.search(r"pub fn files\(.*?\n}", source, re.S).group()
RUNS = 7
with tempfile.TemporaryDirectory() as tmp:
    root = Path(tmp)
    (root / "Cargo.toml").write_text(
        '[package]\nname="benchfiles"\nversion="0.1.0"\nedition="2021"\n'
        '[dependencies]\nwalkdir="2"\n')
    (root / "src").mkdir()
    for shape, dirs, per in [("nested", 100, 100), ("flat1k", 1, 1000), ("flat10k", 1, 10000)]:
        for d in range(dirs):
            sub = root / shape / f"d{d:03}"
            sub.mkdir(parents=True)
            for f in range(per):
                (sub / f"f{f:05}.rs").touch()
    (root / "src/main.rs").write_text("\n".join([
        "use std::path::{Path,PathBuf};", body, "fn main() {",
        '    let d = std::env::args().nth(1).unwrap(); let v = files(Path::new(&d), &["rs"]);',
        '    let n: usize = v.iter().map(|(p,r)| p.as_os_str().len() + r.as_os_str().len()).sum();',
        '    println!("{} {}", v.len(), n);', "}"]))
    (root / "bench.mojo").write_text(generated + "\n".join([
        "", "from std.sys import argv", "", "def main() raises:",
        '    var v = files(String(argv()[1]), ["rs"])', "    var n = 0",
        "    for pair in v:", "        n += pair[0].byte_length() + pair[1].byte_length()",
        '    print(len(v), n)', ""]))
    subprocess.check_call(["cargo", "build", "--release", "--offline", "--quiet"], cwd=root)
    subprocess.check_call(["mojo", "build", "bench.mojo", "-o", "bench-mojo"], cwd=root)
    for shape in ["nested", "flat1k", "flat10k"]:
        times, outputs = {}, {}
        for name, exe in [("rust", "target/release/benchfiles"), ("mojo", "bench-mojo")]:
            samples = []
            for _ in range(RUNS + 1):  # first run warms the cache
                start = time.perf_counter()
                outputs[name] = subprocess.check_output([str(root / exe), shape], cwd=root)
                samples.append(time.perf_counter() - start)
            times[name] = statistics.median(samples[1:]) * 1000
        if outputs["rust"] != outputs["mojo"]:
            raise RuntimeError(f"{shape}: {outputs}")
        print(f"{shape}: files={outputs['rust'].split()[0].decode()} rust={times['rust']:.1f}ms "
              f"mojo={times['mojo']:.1f}ms ratio={times['mojo'] / times['rust']:.1f}")
