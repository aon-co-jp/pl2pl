//! `pl2pl net-run <file> [--work <dir>]`: 変換元の C#(`.cs`)・F#(`.fs`)を `dotnet` で、
//! VC++(`.cpp`)を g++ で実際に動かし、標準出力をそのまま出す(変換後の Rust と比べるための橋渡し)。
//! C# は .NET 10 のファイル単体実行(`dotnet run x.cs`)、F# は作業フォルダーに最小の `.fsproj` を作って
//! `dotnet run`、VC++ は `stdafx.h`/`tchar.h` の互換ヘッダーを作業フォルダーに置いて g++ でビルドする。
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const FSPROJ: &str = "<Project Sdk=\"Microsoft.NET.Sdk\">\n  <PropertyGroup>\n    <OutputType>Exe</OutputType>\n    <TargetFramework>net{V}</TargetFramework>\n    <Nullable>disable</Nullable>\n  </PropertyGroup>\n  <ItemGroup>\n    <Compile Include=\"Program.fs\" />\n  </ItemGroup>\n</Project>\n";

/// 入っている dotnet SDK の主版(例 "10.0")。無ければ None。
fn sdk_major() -> Option<String> {
    let o = Command::new("dotnet").arg("--version").output().ok()?;
    let v = String::from_utf8_lossy(&o.stdout).trim().to_string();
    let mut p = v.split('.');
    Some(format!("{}.{}", p.next()?, "0"))
}

/// 元のプログラムを動かすコマンドを組み立てて実行する。
pub fn run_original(file: &Path, work: &Path) -> Result<Output, String> {
    let ext = file
        .extension()
        .map(|x| x.to_string_lossy().to_lowercase())
        .unwrap_or_default();
    std::fs::create_dir_all(work).map_err(|e| e.to_string())?;
    let abs = std::fs::canonicalize(file).map_err(|e| format!("{}: {e}", file.display()))?;
    let out = match ext.as_str() {
        "cs" => {
            // ファイル単体実行は元フォルダーに bin/obj を作らないよう、作業フォルダーへ写してから動かす
            let dst = work.join(abs.file_name().unwrap());
            std::fs::copy(&abs, &dst).map_err(|e| e.to_string())?;
            Command::new("dotnet")
                .args(["run", "--file"])
                .arg(&dst)
                .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
                .env("DOTNET_NOLOGO", "1")
                .output()
        }
        "fs" | "fsx" => {
            let v = sdk_major().ok_or("dotnet が見つかりません / dotnet not found")?;
            std::fs::write(work.join("app.fsproj"), FSPROJ.replace("{V}", &v))
                .map_err(|e| e.to_string())?;
            std::fs::copy(&abs, work.join("Program.fs")).map_err(|e| e.to_string())?;
            Command::new("dotnet")
                .args(["run", "--project"])
                .arg(work.join("app.fsproj"))
                .env("DOTNET_CLI_TELEMETRY_OPTOUT", "1")
                .env("DOTNET_NOLOGO", "1")
                .output()
        }
        "cpp" | "cc" | "cxx" => {
            let inc = work.join("vcshim");
            std::fs::create_dir_all(&inc).map_err(|e| e.to_string())?;
            for (n, t) in [
                ("stdafx.h", crate::vcpp::SHIM_H),
                ("pch.h", crate::vcpp::SHIM_H),
                ("tchar.h", crate::vcpp::TCHAR_H),
                ("targetver.h", "#pragma once\n"),
            ] {
                std::fs::write(inc.join(n), t).map_err(|e| e.to_string())?;
            }
            let exe: PathBuf = work.join(if cfg!(windows) { "orig.exe" } else { "orig" });
            let b = Command::new("g++")
                .arg("-iquote")
                .arg(&inc)
                .arg("-I")
                .arg(&inc)
                .arg("-include")
                .arg(inc.join("tchar.h"))
                .arg("-o")
                .arg(&exe)
                .arg(&abs)
                .output()
                .map_err(|e| format!("g++: {e}"))?;
            if !b.status.success() {
                return Err(format!("g++ NG: {}", String::from_utf8_lossy(&b.stderr)));
            }
            Command::new(&exe).output()
        }
        _ => return Err(format!("未対応の拡張子 / unsupported extension: {ext}")),
    };
    let o = out.map_err(|e| e.to_string())?;
    if !o.status.success() {
        return Err(format!(
            "実行失敗 / run failed: {}{}",
            String::from_utf8_lossy(&o.stdout),
            String::from_utf8_lossy(&o.stderr)
        ));
    }
    Ok(o)
}
