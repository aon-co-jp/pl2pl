# pl2pl ir --format go: parameters spanning several segments (scripts/matrix-ir.sh)
from flask import Flask

app = Flask(__name__)


@app.route("/files/<int:n>")
def one(n):
    return "one"


@app.route("/files/<path:p>")
def many(p):
    return p


@app.route("/docs/<path:p>/raw")
def raw(p):
    return p
