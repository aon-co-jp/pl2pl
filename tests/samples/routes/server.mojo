@app.get("/mojo/{name}")
fn hello(name: String) -> String:
    return name
