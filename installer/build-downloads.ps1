$ErrorActionPreference='Stop'
Push-Location (Join-Path $PSScriptRoot '..')
try {
New-Item -ItemType Directory -Force components/bin | Out-Null
$compiler="$env:WINDIR\Microsoft.NET\Framework64\v4.0.30319\csc.exe"
& $compiler /nologo /target:winexe /codepage:65001 /optimize+ /r:System.Windows.Forms.dll /r:System.Drawing.dll /r:System.Web.Extensions.dll /resource:installer\categories.txt,categories /out:components\bin\pl2pl-Downloads.exe installer\Downloads.cs
if($LASTEXITCODE){throw 'Downloads build failed'}
$gui=Start-Process components\bin\pl2pl-Downloads.exe -WindowStyle Hidden -ArgumentList '--test' -Wait -PassThru
Write-Output "GUI test $($gui.ExitCode)"; if($gui.ExitCode){throw 'Downloads UI checks failed'}
} finally { Pop-Location }
