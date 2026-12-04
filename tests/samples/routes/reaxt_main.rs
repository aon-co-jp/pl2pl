use reaxt::prelude::*;

fn app(a: App) -> App {
    a.page("docs/[id].rs", RenderMode::Ssr, page)
}
