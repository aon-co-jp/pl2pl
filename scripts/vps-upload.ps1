# Upload the committed HEAD of this repository to a VPS. Run it on your own PC.
# 手元の PC で実行: コミット済みの HEAD だけを VPS に送ります (未追跡ファイルは含みません)。
param(
    [Parameter(Mandatory)][string]$HostName,
    [Parameter(Mandatory)][string]$User,
    [Parameter(Mandatory)][string]$KeyPath,
    [string]$Destination = "/root/repository/pl2pl",
    [switch]$DryRun
)
$ErrorActionPreference = "Stop"
if ($Destination -notmatch '^/[A-Za-z0-9._/-]+$') { throw "Destination: absolute path without spaces or quotes" }
$repo = Split-Path -Parent $PSScriptRoot
$name = "pl2pl-" + (git -C $repo rev-parse --short HEAD) + ".tar.gz"
$archive = Join-Path ([IO.Path]::GetTempPath()) $name
git -C $repo archive --format=tar.gz -o $archive HEAD
if ($LASTEXITCODE) { throw "git archive failed" }
if ($DryRun) { Write-Host "dry run: $archive -> ${User}@${HostName}:$Destination"; return }
$target = "${User}@${HostName}"
ssh -i $KeyPath $target "mkdir -p '$Destination'"
if ($LASTEXITCODE) { throw "ssh failed" }
scp -i $KeyPath $archive "${target}:$Destination/"
if ($LASTEXITCODE) { throw "scp failed" }
ssh -i $KeyPath $target "tar -xzf '$Destination/$name' -C '$Destination'"
if ($LASTEXITCODE) { throw "extract failed" }
Write-Host "uploaded $name to ${target}:$Destination"
