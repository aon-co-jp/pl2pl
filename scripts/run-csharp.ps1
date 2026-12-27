$env:Path = "$env:USERPROFILE\.cargo\bin;" + $env:Path
$root = "F:\sandbox\pl2pl\pl2pl-latest"; $d = "F:\sandbox\pl2pl\stars-out4\csharp-fixed"
New-Item -ItemType Directory -Force $d | Out-Null
Start-Process python -ArgumentList "-I","$root\scripts\stars-loop.py","$root\target\release\pl2pl.exe",$d,"--lang","c#","--top","100","--n","5","--seed","11" -WorkingDirectory $root -RedirectStandardOutput "$d\run.log" -RedirectStandardError "$d\run.err" -WindowStyle Hidden
"started c#"
