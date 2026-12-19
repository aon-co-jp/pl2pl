"""Compare the three generated programs in an isolated directory."""
import pathlib
import os
import shutil
import subprocess
import sys
import tempfile

def check(tool, rmojo):
    seeds = [pathlib.Path(__file__).with_name(name) for name in ("buffers.mojo", "buffers-raw-ptr.rs")]
    with tempfile.TemporaryDirectory() as path:
        folder = pathlib.Path(path)
        def run(*args):
            return subprocess.check_output(args, text=True, timeout=60)
        def run_env(env, *args):
            merged = os.environ.copy()
            merged.update(env)
            return subprocess.check_output(args, text=True, timeout=60, env=merged)
        def convert(source, target, path):
            return run(tool, "portable", source, target, path)
        formats = {
            "rmojo": "sample.mojo", "mem-python": "sample.py", "mem-rust": "sample.rs",
            "mem-c": "sample.c", "mem-cpp": "sample.cpp", "mem-csharp": "sample.cs",
            "mem-fsharp": "sample.fsx", "mem-php": "sample.php", "mem-perl": "sample.pl",
            "mem-ruby": "sample.rb", "mem-cobol": "sample.cbl",
        }
        for index, seed in enumerate(seeds):
            source_name = "rmojo" if seed.suffix == ".mojo" else "mem-rust"
            outputs = {}
            for name, filename in formats.items():
                output = convert(source_name, name, seed)
                outputs[name] = folder / f"{index}-{filename}"
                outputs[name].write_text(output, encoding="utf-8")
            for name, filename in formats.items():
                for target in formats:
                    assert convert(name, target, outputs[name]) == outputs[target].read_text()
            exe = folder / (f"{index}-sample.exe" if sys.platform == "win32" else f"{index}-sample")
            run("rustc", "--edition", "2021", outputs["mem-rust"], "-o", exe)
            expected = "90\n-1\n120\n305419896\n" if index == 0 else "65\n0\n"
            memory = pathlib.Path(__file__).parents[2] / "RMojo-Memory"
            libdir = memory / "target" / "debug"
            c_exe = folder / f"{index}-c-sample"
            cpp_exe = folder / f"{index}-cpp-sample"
            run("cc", "-I", memory / "include", outputs["mem-c"], "-L", libdir,
                "-Wl,-rpath," + str(libdir), "-lrmojo_memory", "-o", c_exe)
            run("c++", "-I", memory / "include", outputs["mem-cpp"], "-L", libdir,
                "-Wl,-rpath," + str(libdir), "-lrmojo_memory", "-o", cpp_exe)
            commands = [(sys.executable, outputs["mem-python"]), (exe,),
                        (rmojo, "run", outputs["rmojo"]), (c_exe,), (cpp_exe,)]
            env = {"RMEM_LIBRARY": str(libdir / "librmojo_memory.so"),
                   "LD_LIBRARY_PATH": str(libdir) + os.pathsep + os.environ.get("LD_LIBRARY_PATH", "")}
            for language, program in (("mem-php", "php"), ("mem-perl", "perl"), ("mem-ruby", "ruby")):
                if shutil.which(program):
                    commands.append((program, outputs[language]))
            if shutil.which("php"):
                ffi = subprocess.run(["php", "-r", "exit(extension_loaded('FFI') ? 0 : 1);"], check=False)
                if ffi.returncode != 0:
                    commands = [cmd for cmd in commands if cmd[0] != "php"]
            if shutil.which("perl"):
                ffi = subprocess.run(["perl", "-MFFI::Platypus", "-e", "1"], check=False,
                                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                if ffi.returncode != 0:
                    commands = [cmd for cmd in commands if cmd[0] != "perl"]
            if shutil.which("cobc"):
                cobol_exe = folder / f"{index}-cobol-sample"
                run("cobc", "-x", "-free", "-fstatic-call", outputs["mem-cobol"], "-L", libdir,
                    "-lrmojo_memory", "-o", cobol_exe)
                commands.append((cobol_exe,))
            if shutil.which("dotnet"):
                project = folder / f"{index}-csproj"
                project.mkdir()
                cs_file = outputs["mem-csharp"]
                (project / "Program.cs").write_text(cs_file.read_text(encoding="utf-8"), encoding="utf-8")
                (project / "Program.csproj").write_text("<Project Sdk=\"Microsoft.NET.Sdk\"><PropertyGroup><OutputType>Exe</OutputType><TargetFramework>net8.0</TargetFramework></PropertyGroup></Project>", encoding="utf-8")
                run("dotnet", "build", project / "Program.csproj", "--nologo", "-o", project / "out")
                commands.append(("dotnet", project / "out" / "Program.dll"))
                commands.append(("dotnet", "fsi", outputs["mem-fsharp"]))
            for cmd in commands:
                is_cobol = str(cmd[0]).endswith("cobol-sample")
                result = run_env(env, *cmd) if cmd[0] in {"php", "perl", "ruby", "dotnet"} or is_cobol else run(*cmd)
                if is_cobol:
                    result = "".join(f"{int(line)}\n" for line in result.splitlines())
                assert result == expected, (cmd, result, expected)
                print(cmd[0], f"source {source_name} OK")

if __name__ == "__main__":
    check(*sys.argv[1:])
