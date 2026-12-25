set -eu
source ~/.local/share/pl2pl-build/mojo/bin/activate
export PYTHONPATH="$PWD/studio"
export RFAREA_LIB=/tmp/pl2pl-rf-build/debug/librfarea.so
mojo run dist/menu.mojo > dist/mojo.txt
diff --strip-trailing-cr dist/windows.txt dist/mojo.txt
export PL2PL_PROFILE=dist/mojo.txt
granian --interface asgi --host 127.0.0.1 --port 18956 studio.serve:app > dist/granian.log 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
sleep 3
curl -fsS http://127.0.0.1:18956/ > dist/mojo-studio.html
grep -q 'WebAssembly.instantiate' dist/mojo-studio.html
test "$(curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:18956/other)" = 404
echo 'Mojo RFaRea / Hyper / Tokio / WASM OK'