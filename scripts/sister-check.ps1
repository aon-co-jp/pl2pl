# Local PC: cargo check --locked on sister repos. Never edits sources; targets go to ci-target.
param([string]$Root = "F:\sandbox", [string]$Out = "F:\sandbox\pl2pl\sister-out")
$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
New-Item -ItemType Directory -Force $Out | Out-Null
$names = "RMojo","RFaRea","RFastAPI","Reaxt","RPoem","RJSON","RHTML","Rnpm","RPoRea","RS-SmartTCP","open-cpu","open-web-server","open-sandbox"
foreach ($n in $names) {
  $p = Join-Path $Root $n
  if (-not (Test-Path "$p\Cargo.toml")) { continue }
  Start-Process powershell -WindowStyle Hidden -ArgumentList "-NoProfile","-Command", @"
`$env:Path = '$env:Path'; `$env:CARGO_TARGET_DIR = 'F:\sandbox\pl2pl\ci-target\$n'
`$t = Get-Date; Set-Location '$p'
`$log = cargo check --locked 2>&1 | Out-String
`$rc = `$LASTEXITCODE
`$tail = (`$log -split "`n" | Select-Object -Last 8) -join "`n"
`$o = @{repo='$n'; rc=`$rc; sec=[int]((Get-Date)-`$t).TotalSeconds; tail=`$tail} | ConvertTo-Json -Compress
Add-Content -Path '$Out\sister.jsonl' -Value `$o -Encoding utf8
"@
}
"started"
