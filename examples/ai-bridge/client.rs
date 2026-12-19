use std::{env, path::Path, process::Command};

pub fn predict(model: &str, features: [f64; 4]) -> Result<String, String> {
    let python = env::var_os("PL2PL_PYTHON").unwrap_or_else(|| "python3".into());
    let script = Path::new(&env::var_os("PL2PL_AI_DIR").ok_or("set PL2PL_AI_DIR")?).join("infer.py");
    let result = Command::new(python)
        .arg(script)
        .arg(model)
        .args(features.map(|x| x.to_string()))
        .output()
        .map_err(|e| e.to_string())?;
    if !result.status.success() {
        return Err(String::from_utf8_lossy(&result.stderr).trim().to_owned());
    }
    Ok(String::from_utf8_lossy(&result.stdout).trim().to_owned())
}

#[test]
fn iris() {
    assert_eq!(predict("iris", [5.1, 3.5, 1.4, 0.2]).unwrap(), "setosa");
    assert_eq!(predict("iris", [6.3, 3.3, 6.0, 2.5]).unwrap(), "virginica");
    assert!(predict("unknown", [0.0; 4]).is_err());
    assert!(predict("iris", [f64::NAN; 4]).is_err());
}
