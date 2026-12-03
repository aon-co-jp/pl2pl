//! build.sh でビルドした元のプログラムを呼ぶ橋渡し。時間と出力の量に上限を付ける。
use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(30);
const MAX_OUTPUT: u64 = 1024 * 1024;

fn run(bin: &str) -> String {
    run_limited(bin).unwrap_or_else(|e| match e.kind() {
        io::ErrorKind::NotFound => format!("error: {e} (build.sh を先に実行してください)"),
        _ => format!("error: {e}"),
    })
}

fn run_limited(bin: &str) -> io::Result<String> {
    let mut child = Command::new(bin).stdout(Stdio::piped()).spawn()?;
    let pipe = child.stdout.take().expect("stdout is piped");
    let reader = std::thread::spawn(move || {
        let mut output = Vec::new();
        pipe.take(MAX_OUTPUT)
            .read_to_end(&mut output)
            .map(|_| output)
    });
    let started = Instant::now();
    while child.try_wait()?.is_none() {
        if started.elapsed() > TIMEOUT {
            child.kill()?;
            child.wait()?;
            return Err(io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    let output = reader.join().expect("reader thread")?;
    Ok(String::from_utf8_lossy(&output).into_owned())
}
