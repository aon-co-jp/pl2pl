param([string]$Ndk = $env:ANDROID_NDK_HOME)
$ErrorActionPreference = "Stop"
if (!$Ndk) { throw "Set ANDROID_NDK_HOME or pass -Ndk" }
$bin = Join-Path $Ndk 'toolchains\llvm\prebuilt\windows-x86_64\bin'
$clang = Join-Path $bin 'clang.exe'
if (!(Test-Path $clang)) { throw "Missing $clang" }
$root = Split-Path $PSScriptRoot
New-Item -ItemType Directory -Force "$root\dist\android-arm64" | Out-Null
rustc --edition 2021 -O --target aarch64-linux-android -C "linker=$clang" -C link-arg=--target=aarch64-linux-android24 "$PSScriptRoot\portable.rs" -o "$root\dist\android-arm64\pl2pl-portable"
if ($LASTEXITCODE) { throw "Android build failed" }
