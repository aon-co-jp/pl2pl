use axum::{routing::get, Router};

fn app() -> Router {
    Router::new().route("/items/{id}", get(show).delete(remove))
}
