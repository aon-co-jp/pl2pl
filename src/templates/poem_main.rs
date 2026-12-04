//! pl2pl が生成した Web 入口。POST /cobol_to.Program/Run {"program": "名前"}
use poem::{
    endpoint::StaticFilesEndpoint,
    handler,
    http::StatusCode,
    listener::TcpListener,
    middleware::{SetHeader, SizeLimit},
    post,
    web::Json,
    EndpointExt, Route, Server,
};
use serde_json::{json, Value};
use std::time::Duration;

const MAX_BODY: usize = 64 * 1024;
const TIMEOUT: Duration = Duration::from_secs(30);

/// 登録表の戻り値: 文字列(変換した COBOL)か、(出力, 終了コード)(元のプログラムの橋渡し)
trait Outcome {
    fn split(self) -> (String, i32);
}

impl Outcome for String {
    fn split(self) -> (String, i32) {
        (self, 0)
    }
}

impl Outcome for (String, i32) {
    fn split(self) -> (String, i32) {
        self
    }
}

/// 終了コードは 0 以外のときだけ応答に入れる
fn reply(result: impl Outcome) -> serde_json::Value {
    match result.split() {
        (output, 0) => serde_json::json!({ "output": output }),
        (output, exit) => serde_json::json!({ "output": output, "exit": exit }),
    }
}

#[handler]
async fn run(Json(body): Json<Value>) -> (StatusCode, Json<Value>) {
    let name = body["program"].as_str().unwrap_or("");
    let Some(&(_, program)) = cobol_to_out::PROGRAMS.iter().find(|(n, _)| *n == name) else {
        return (StatusCode::NOT_FOUND, Json(json!({ "code": "not_found" })));
    };
    // 変換したプログラムは同期処理なので、非同期の実行スレッドを塞がない場所で動かす
    match tokio::time::timeout(TIMEOUT, tokio::task::spawn_blocking(program)).await {
        Ok(Ok(result)) => (StatusCode::OK, Json(reply(result))),
        Ok(Err(_)) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(json!({ "code": "internal" })),
        ),
        Err(_) => (
            StatusCode::GATEWAY_TIMEOUT,
            Json(json!({ "code": "deadline_exceeded" })),
        ),
    }
}

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = Route::new()
        .at(
            "/cobol_to.Program/Run",
            post(run).with(SizeLimit::new(MAX_BODY)),
        )
        .nest(
            "/",
            StaticFilesEndpoint::new("web").index_file("index.html"),
        )
        .with(SetHeader::new().overriding("x-content-type-options", "nosniff"));
    Server::new(TcpListener::bind("127.0.0.1:8080"))
        .run(app)
        .await
}
