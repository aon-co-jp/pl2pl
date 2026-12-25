//! Dependency-free Linux compute node and SSH client.
#[path = "../src/portable.rs"]
mod portable;
mod checks {
    use crate::portable::translate;
    include!("../src/portable_checks.rs");
    pub fn test() -> Result<(), String> {
        for a in ["cobol", "c", "cpp", "fortran", "pascal", "php", "perl"] {
            for b in ["spring", "spring-boot", "fastapi", "axum", "poem"] {
                check(a, b)?
            }
        }
        println!("PASS 35/35 (generation)");
        Ok(())
    }
}
use std::{
    env, fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::Command,
};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
const TOOLS: &[(&str, &str)] = &[
    ("codex", "codex"),
    ("claude", "claude"),
    ("cursor", "cursor-agent"),
    ("grok", "grok"),
    ("gemini", "gemini"),
    ("copilot", "copilot"),
    ("aider", "aider"),
    ("opencode", "opencode"),
    ("goose", "goose"),
    ("qwen", "qwen"),
    ("cline", "cline"),
    ("kiro", "kiro-cli"),
    ("gdb", "gdb"),
    ("lldb", "lldb"),
];
fn resolve(id: &str) -> Option<PathBuf> {
    let exe = TOOLS.iter().find(|(k, _)| *k == id)?.1;
    let mut dirs: Vec<_> = env::split_paths(&env::var_os("PATH")?)
        .filter(|p| p.is_absolute())
        .collect();
    if let Some(home) = env::var_os("HOME") {
        dirs.push(PathBuf::from(home).join(".local/bin"))
    }
    if let Some(p) = env::var_os(format!("PL2PL_{}_BIN", id.to_ascii_uppercase())) {
        let p = PathBuf::from(p);
        return (p.is_absolute() && p.is_file()).then_some(p);
    }
    for name in [exe, if id == "cursor" { "agent" } else { exe }] {
        for dir in &dirs {
            for suffix in if cfg!(windows) {
                [".exe", ".com"]
            } else {
                ["", ""]
            } {
                let p = dir.join(format!("{name}{suffix}"));
                if p.is_file() {
                    return Some(p);
                }
            }
        }
    }
    None
}
fn launch(id: &str, dir: &Path) -> Res<()> {
    let exe = resolve(id).ok_or_else(|| {
        format!(
            "Missing CLI: {id}. Install it or configure PL2PL_{}_BIN",
            id.to_ascii_uppercase()
        )
    })?;
    let mut cmd = Command::new(exe);
    match id {
        "goose" => {
            cmd.arg("session");
        }
        "gdb" => {
            cmd.args(["-nx", "-iex", "set auto-load off"]);
        }
        "lldb" => {
            cmd.arg("--no-lldbinit");
        }
        _ => (),
    }
    if !cmd.current_dir(dir).status()?.success() {
        return Err("tool exited with an error".into());
    }
    Ok(())
}
fn stream(from: &str, to: &str) -> Res<()> {
    let mut s = String::new();
    io::stdin().take(1048577).read_to_string(&mut s)?;
    if s.len() > 1048576 {
        return Err("input exceeds 1 MiB".into());
    }
    print!("{}", portable::translate(from, to, &s)?);
    Ok(())
}
fn batch(from: &str, to: &str, src: &str, out: &str) -> Res<()> {
    let rank: usize = env::var("SLURM_PROCID")
        .or_else(|_| env::var("OMPI_COMM_WORLD_RANK"))
        .unwrap_or("0".into())
        .parse()?;
    let size: usize = env::var("SLURM_NTASKS")
        .or_else(|_| env::var("OMPI_COMM_WORLD_SIZE"))
        .unwrap_or("1".into())
        .parse()?;
    if rank >= size {
        return Err("invalid task rank".into());
    }
    let mut paths = fs::read_dir(src)?
        .map(|e| e.map(|p| p.path()))
        .collect::<io::Result<Vec<_>>>()?;
    paths.retain(|p| p.is_file() && !p.is_symlink());
    paths.sort();
    fs::create_dir_all(out)?;
    if fs::canonicalize(src)? == fs::canonicalize(out)? {
        return Err("use a separate output directory".into());
    }
    let mut failed = 0;
    for path in paths.iter().skip(rank).step_by(size) {
        let result = (|| -> Res<()> {
            if fs::metadata(path)?.len() > 1048576 {
                return Err("file exceeds 1 MiB".into());
            }
            let code = portable::translate(from, to, &fs::read_to_string(path)?)?;
            let mut file = path.file_name().unwrap().to_owned();
            file.push(".converted");
            fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(Path::new(out).join(file))?
                .write_all(code.as_bytes())?;
            Ok(())
        })();
        match result {
            Ok(()) => println!("{rank}\tOK\t{}", path.display()),
            Err(e) => {
                failed += 1;
                eprintln!("{rank}\tFAIL\t{}\t{e}", path.display())
            }
        }
    }
    if failed > 0 {
        return Err(format!("{failed} files failed").into());
    }
    Ok(())
}
fn token(s: &str) -> bool {
    !s.is_empty()
        && !s.starts_with('-')
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
}
fn run(args: &[String]) -> Res<()> {
    match args{
        [op] if op=="test"=>checks::test().map_err(Into::into),
        [op] if op=="tools"=>{for (id,_) in TOOLS{println!("{id}\t{}",resolve(id).map(|p|p.display().to_string()).unwrap_or_else(||"-".into()))} Ok(())},
        [op,id,dir] if op=="open"=>launch(id,Path::new(dir)),
        [op,from,to] if op=="convert"=>stream(from,to),
        [op,from,to,src,out] if op=="batch"=>batch(from,to,src,out),
        [op,id,hex] if op=="workspace"=>{
            if !hex.is_ascii()||hex.len()%2!=0||hex.len()>8192{return Err("invalid path".into())}
            let bytes=(0..hex.len()).step_by(2).map(|i|u8::from_str_radix(&hex[i..i+2],16)).collect::<Result<Vec<_>,_>>()?;
            let path=String::from_utf8(bytes)?;
            let home=fs::canonicalize(PathBuf::from(env::var_os("HOME").ok_or("HOME")?).join("pl2pl"))?;
            let dir=fs::canonicalize(home.join(path))?;
            if !dir.starts_with(&home)||dir==home{return Err("workspace must be inside ~/pl2pl".into())}
            launch(id,&dir)
        }
        [op,host,action,rest @ ..] if op=="ssh"&&token(host)=>{
            let (interactive,sub)=match (action.as_str(),rest){
                ("test"|"tools",[]) =>(false,action.clone()),
                ("convert",[a,b]) if token(a)&&token(b)=>(false,format!("convert {a} {b}")),
                ("open",[id,path]) if TOOLS.iter().any(|(k,_)|*k==id)&&!path.is_empty()=>(true,format!("workspace {id} {}",path.bytes().map(|b|format!("{b:02x}")).collect::<String>())),
                _=>return Err("invalid SSH operation".into())
            };
            let status=Command::new("ssh").args(["-o","StrictHostKeyChecking=yes","-o","ForwardAgent=no","-o","ClearAllForwardings=yes",if interactive{"-t"}else{"-T"},host,&format!("exec \"$HOME/.local/bin/pl2pl-node\" {sub}")]).status()?;
            if !status.success(){return Err("SSH operation failed".into())}Ok(())
        }
        _=>Err("pl2pl-node test | tools | open TOOL DIR | convert FROM TO | batch FROM TO INPUT OUTPUT | ssh HOST test|tools|convert FROM TO|open TOOL PROJECT".into())
    }
}
fn main() {
    if let Err(e) = run(&env::args().skip(1).collect::<Vec<_>>()) {
        eprintln!("{e}");
        std::process::exit(1)
    }
}
