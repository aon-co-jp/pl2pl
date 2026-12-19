#!/usr/bin/env bash
set -eu
cache=${VIEW_CACHE:-$HOME/.cache/view19}
mkdir -p "$cache"
cd "$cache"
export PATH="$cache/elixir/bin:$PATH"
test ! -e ask/src/main.rs || test -f .view-fixtures
touch .view-fixtures
mkdir -p ask/src
printf '[package]\nname="ask"\nversion="0.1.0"\nedition="2021"\n[dependencies]\naskama="0.14"\n' >ask/Cargo.toml
echo 'fn main(){}' >ask/src/main.rs
cargo build --manifest-path ask/Cargo.toml
echo '<project><modelVersion>4.0.0</modelVersion><groupId>test</groupId><artifactId>test</artifactId><version>1</version><dependencies><dependency><groupId>org.thymeleaf</groupId><artifactId>thymeleaf</artifactId><version>3.1.3.RELEASE</version></dependency></dependencies></project>' >pom.xml
mvn -B dependency:build-classpath -Dmdep.outputFile=cp
export HEX_CACERTS_PATH=/etc/ssl/certs/ca-certificates.crt
echo 'Mix.install([{:phoenix_live_view, "1.0.18"}, {:phoenix, "~> 1.7.0"}, {:plug, "~> 1.16.0"}])' >mix.exs
elixir mix.exs
