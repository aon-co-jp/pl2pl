// RPoRea の入口: Reaxt の App(画面は SSR、呼び出しは Connect 形式)を RPoem 上で起動する。
// POST /cobol_to.Program/Run  {"program": "名前"} → {"output": "..."}
// 依存の置き場所は環境変数 RPOREA_DIR(既定 ../RPoRea)。隣に Reaxt と RPoem が必要。
use rporea::reaxt::{
    app::App,
    backend::{Ctx, Denied, Module},
};
use std::sync::{mpsc, Arc};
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

fn run(ctx: &Ctx, body: &str) -> Result<String, Denied> {
    if body.len() > MAX_BODY {
        return Err(Denied::new(413, "body too large"));
    }
    // JSON 以外を断る(別サイトからのフォーム送信による実行を防ぐ)
    if !ctx.header("content-type").is_some_and(|v| v.starts_with("application/json")) {
        return Err(Denied::new(400, "content-type must be application/json"));
    }
    let input: serde_json::Value = serde_json::from_str(body).map_err(|_| Denied::new(400, "invalid JSON"))?;
    let name = input["program"].as_str().unwrap_or("");
    let Some((_, program)) = cobol_to_out::PROGRAMS.iter().find(|(n, _)| *n == name) else {
        return Err(Denied::new(404, "program not found"));
    };
    // 同期処理なので別スレッドで実行し、時間を区切って待つ
    let program = *program;
    let result = tokio::task::block_in_place(|| {
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(program());
        });
        rx.recv_timeout(TIMEOUT)
    });
    match result {
        Ok(result) => Ok(reply(result).to_string()),
        Err(mpsc::RecvTimeoutError::Timeout) => Err(Denied::new(504, "program timed out")),
        Err(mpsc::RecvTimeoutError::Disconnected) => Err(Denied::new(500, "program failed (see server log)")),
    }
}

// web-begin
fn element(tag: &str, text: &str) -> rporea::reaxt::react::VNode {
    use rporea::reaxt::react::VNode;
    VNode::element(tag).child(VNode::text(text)).build()
}

fn index() -> rporea::reaxt::react::VNode {
    use rporea::reaxt::react::VNode;
    let programs = cobol_to_out::PROGRAMS.iter().map(|(name, _)| element("li", name));
    VNode::element("main")
        .child(element("h1", "プログラムを実行 / Run a program"))
        .child(VNode::element("ul").children(programs).build())
        .child(VNode::element("input").attr("id", "name").attr("placeholder", "program").build())
        .child(VNode::element("button").attr("id", "go").child(VNode::text("実行 / Run")).build())
        .child(VNode::element("pre").attr("id", "out").build())
        .build()
}

fn with_web(app: App) -> App {
    use rporea::reaxt::RenderMode;
    app.page("index.rs", RenderMode::Ssr, |_| index())
        .asset("/app.js", "text/javascript; charset=utf-8", include_bytes!("../web/app.js").to_vec())
        .asset("/style.css", "text/css; charset=utf-8", include_bytes!("../web/style.css").to_vec())
        .head("<link rel=\"stylesheet\" href=\"/style.css\"><script type=\"module\" src=\"/app.js\"></script>")
}
// web-end

#[tokio::main]
async fn main() -> std::io::Result<()> {
    let app = App::new("programs").module(Module::new().method("cobol_to.Program", "Run", run));
    let app = with_web(app); // web
    println!("listening on http://127.0.0.1:8080  (POST /cobol_to.Program/Run)");
    rporea::serve(Arc::new(app.finish()), ([127, 0, 0, 1], 8080)).await
}
