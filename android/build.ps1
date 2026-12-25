param([string]$Sdk="$env:LOCALAPPDATA\Android\Sdk",[string]$Store="$HOME\.android\pl2pl-release.p12")
$ErrorActionPreference='Stop'
$tools="$Sdk\build-tools\35.0.0"; $api="$Sdk\platforms\android-35\android.jar"
function Check-Step { if ($LASTEXITCODE) {throw "Build step failed: $LASTEXITCODE"} }
if(!$env:PL2PL_STORE_PASS){throw 'Set PL2PL_STORE_PASS'}
$dir="$pwd\dist\android-"+[Guid]::NewGuid().ToString('N')
New-Item -ItemType Directory "$dir\classes","$dir\assets","$dir\res\drawable" -Force | Out-Null
Copy-Item dist/pl2pl-studio.html "$dir\assets\"
Copy-Item studio/studio-icon.png "$dir\res\drawable\icon.png"
& "$tools\aapt2.exe" compile --dir "$dir\res" -o "$dir\res.zip"; Check-Step
& "$tools\aapt2.exe" link -I $api --manifest android/AndroidManifest.xml -A "$dir\assets" -o "$dir\raw.apk" "$dir\res.zip"; Check-Step
javac -source 8 -target 8 -encoding UTF-8 -classpath $api -d "$dir\classes" android/Studio.java; Check-Step
$files=(Get-ChildItem "$dir\classes" -Filter '*.class' -Recurse).FullName
& "$tools\d8.bat" --lib $api --min-api 26 --output $dir $files; Check-Step
Push-Location $dir
try {& "$tools\aapt.exe" add raw.apk classes.dex; Check-Step}finally{Pop-Location}
& "$tools\zipalign.exe" -f -p 4 "$dir\raw.apk" "$dir\aligned.apk"; Check-Step
& "$tools\apksigner.bat" sign --ks $Store --ks-pass env:PL2PL_STORE_PASS --out dist/pl2pl-studio.apk "$dir\aligned.apk"; Check-Step
& "$tools\apksigner.bat" verify --verbose dist/pl2pl-studio.apk; Check-Step