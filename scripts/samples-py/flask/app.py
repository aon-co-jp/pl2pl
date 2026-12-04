from flask import Flask, request, jsonify

app = Flask(__name__)


@app.route("/hello")
def hello():
    return "HELLO"


@app.route("/add/<int:n>")
def add(n):
    return jsonify({"result": n + 1})


@app.route("/echo", methods=["POST"])
def echo():
    data = request.get_json()
    return jsonify(data)
