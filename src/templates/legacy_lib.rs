//! build.sh でビルドした元のプログラムを呼ぶ橋渡し。時間と出力の量に上限を付ける。
use std::io::{self, Read};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const TIMEOUT: Duration = Duration::from_secs(30);
const MAX_OUTPUT: u64 = 1024 * 1024;

fn run(bin: &str) -> (String, i32) {
    // 起動できないときは panic にして、入口に 500(時間切れは 504)を返させる。詳細はサーバーのログへ
    run_limited(bin).unwrap_or_else(|e| panic!("{bin}: {e} (build.sh を先に実行してください)"))
}

fn run_limited(bin: &str) -> io::Result<(String, i32)> {
    let mut child = Command::new(bin)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let pipe = child.stdout.take().expect("stdout is piped");
    let reader = std::thread::spawn(move || {
        let mut pipe = pipe;
        let mut output = Vec::new();
        (&mut pipe).take(MAX_OUTPUT).read_to_end(&mut output)?;
        // 残りは読み捨てる(途中で閉じると、相手が書き込みの失敗で落ちる)
        io::copy(&mut pipe, &mut io::sink())?;
        Ok::<_, io::Error>(output)
    });
    let started = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if started.elapsed() > TIMEOUT {
            child.kill()?;
            child.wait()?;
            return Err(io::ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(5));
    };
    let output = reader.join().expect("reader thread")?;
    // 起動用の sh が、呼ぶ先(php など)を実行できなかった
    if matches!(status.code(), Some(126 | 127)) && output.is_empty() {
        return Err(io::Error::other("the program could not be started"));
    }
    // シグナルで落ちた(終了コードが無い)ときは成功にしない
    if status.code().is_none() {
        return Err(io::Error::other(format!("the program crashed: {status}")));
    }
    if !status.success() {
        eprintln!("{bin}: {status}");
    }
    let text = String::from_utf8_lossy(&output).into_owned();
    Ok((text, status.code().unwrap_or(-1)))
}
