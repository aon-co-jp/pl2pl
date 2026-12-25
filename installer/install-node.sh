#!/bin/sh
set -eu
cd "$(dirname "$0")"
./pl2pl-node test
install -Dm755 pl2pl-node "$HOME/.local/bin/pl2pl-node"
