# Run from the repository root after building both debug executables.
param([string]$Compiler = "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe")
$ErrorActionPreference = 'Stop'
$id = [guid]::NewGuid().ToString('N')
$work = New-Item -ItemType Directory -Path (Join-Path $env:TEMP "pl2pl-test-$id")
$dest = Join-Path $work.FullName 'Installed app'
$key = "HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\pl2pl-test-${id}_is1"
$before = [Environment]::GetEnvironmentVariable('Path','User')
$bin = (Resolve-Path 'target/debug').Path
$check = (Resolve-Path 'port/check-installed.cjs').Path
if (Test-Path -LiteralPath $key) { throw 'Test identifier already registered' }
$version = (Get-Content 'Cargo.toml' | Select-String '^version = "([^"]+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
if (!$version) { throw 'Missing package version' }
& $Compiler /Q "/DInstallTestId=$id" "/DAppVersion=$version" "/DExeDir=$bin" "/O$work" /Fsetup installer/pl2pl.iss
if ($LASTEXITCODE) { throw 'Inno Setup build failed' }
function Invoke-TestSetup([string]$File, [string]$Options) {
    $process = Start-Process -FilePath $File -WindowStyle Hidden -Wait -PassThru -ArgumentList "/VERYSILENT /NORESTART /SUPPRESSMSGBOXES $Options"
    if ($process.ExitCode) { throw "Setup exit code $($process.ExitCode)" }
}
Write-Output "Test files: $work"
Invoke-TestSetup "$work\setup.exe" "/CURRENTUSER /TASKS=!addpath /GROUP=pl2pl-test-$id /DIR=`"$dest`" /LOG=`"$work\install.log`""
$location = (Get-ItemProperty -LiteralPath $key).InstallLocation
if ($location.TrimEnd('\') -ne $dest) { throw 'Unexpected installation path' }
try {
    foreach ($name in 'pl2pl.exe','pl2pl-port.exe','README.md','README.japan.md','LICENSE') {
        $source = if ($name.EndsWith('.exe')) { Join-Path $bin $name } else { $name }
        if ((Get-FileHash $source).Hash -ne (Get-FileHash "$dest\$name").Hash) { throw "Mismatch: $name" }
    }
    if ([Environment]::GetEnvironmentVariable('Path','User') -cne $before) { throw 'PATH changed during install' }
    & node $check $dest $work.FullName
    if ($LASTEXITCODE) { throw 'Installed CLI checks failed' }
} finally {
    Invoke-TestSetup "$dest\unins000.exe" "/LOG=`"$work\uninstall.log`""
}
if ((Test-Path $key) -or (Test-Path $dest) -or ([Environment]::GetEnvironmentVariable('Path','User') -cne $before)) {
    throw 'Check registry, installation directory and user PATH after uninstall'
}
Write-Output 'PASS install, 5 hashes, uninstall and user PATH'
