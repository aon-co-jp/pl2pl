use rfarea::{cosmo::Gateway, tauri_compat::TauriV2Commands, Component, Text};
use std::io::Read;

fn run(operation: &str, input: &str) -> Result<String, String> {
    let mut commands = TauriV2Commands::new();
    commands
        .register("convert_page", |json| {
            let data: serde_json::Value = serde_json::from_str(json).map_err(|_| "invalid JSON")?;
            pl2pl_port::runtime_from(
                match data.get("from") {
                    None => "html",
                    Some(v) => v.as_str().ok_or("invalid source format")?,
                },
                data["source"].as_str().ok_or("missing source")?,
                data["target"].as_str().ok_or("missing target")?,
            )
        })
        .map_err(|e| e.to_string())?;
    let mut gateway = Gateway::default();
    gateway.register("pages", "type Query { convertedPage: String! }")?;
    gateway.trust_query("page.convert", "pages", "convertedPage")?;
    gateway
        .dispatch(operation, |_, _| commands.invoke("convert_page", input))?
        .map_err(|e| e.to_string())
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
    let mut input = String::new();
    std::io::stdin().take(131073).read_to_string(&mut input)?;
    if input.len() > 131072 {
        return Err("request too large".into());
    }
    let result = run("page.convert", &input)?;
    match std::env::args().nth(1).as_deref() {
        None => print!("{result}"),
        Some("--preview") => {
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await?;
            eprintln!("http://{}/", listener.local_addr()?);
            let mut spec = rfarea::adaptive::Page::new("pl2pl");
            spec.dynamic = true;
            let (stream, _) = listener.accept().await?;
            rfarea::server::serve_adaptive(
                stream,
                spec,
                |_| true,
                move || format!("<pre>{}</pre>", Text(&result).render()),
            )
            .await?;
        }
        _ => return Err("usage: pl2pl-port [--preview]".into()),
    }
    Ok(())
}
#[test]
fn trusted_only() {
    let data = r#"{"source":"<p>東京</p>","target":"vue"}"#;
    assert!(run("query { convertedPage }", data).is_err());
    assert!(run("page.convert", "{}").is_err());
    assert_eq!(
        run("page.convert", data).unwrap(),
        "<template><p>東京</p></template>\n"
    );
}
