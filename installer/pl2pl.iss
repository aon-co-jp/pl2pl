; pl2pl Windows installer (Inno Setup 6)
; ビルド: ISCC /DAppVersion=0.1.0 /DArch=x64 /DExeDir=..\target\release installer\pl2pl.iss
#ifndef AppVersion
  #define AppVersion "0.1.0"
#endif
#ifndef Arch
  #define Arch "x64"
#endif
#ifndef ExeDir
  #define ExeDir "..\target\release"
#endif

[Setup]
#ifdef InstallTestId
AppId=pl2pl-test-{#InstallTestId}
#else
AppId={{9C3E7B52-1A64-4D08-8F2B-6B7D0E4A93C1}
#endif
AppName=pl2pl
AppVersion={#AppVersion}
AppPublisher=aon-co-jp
AppPublisherURL=https://github.com/aon-co-jp/pl2pl
DefaultDirName={autopf}\pl2pl
DefaultGroupName=pl2pl
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir=..\dist
OutputBaseFilename=installer
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\pl2pl.exe
LicenseFile=..\LICENSE
#if Arch == "arm64"
ArchitecturesAllowed=arm64
ArchitecturesInstallIn64BitMode=arm64
#else
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
#endif

[Languages]
Name: "japanese"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "german"; MessagesFile: "compiler:Languages\German.isl"
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"

[Tasks]
Name: "addpath"; Description: "PATH に追加 / Add to PATH"; Flags: unchecked

[Files]
Source: "{#ExeDir}\pl2pl.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#ExeDir}\pl2pl-port.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\components\bin\*.exe"; DestDir: "{app}"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.japan.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\pl2pl GitHub Downloads"; Filename: "{app}\pl2pl-Downloads.exe"; WorkingDir: "{app}"; Check: FileExists(ExpandConstant('{app}\pl2pl-Downloads.exe'))
Name: "{group}\pl2pl TEST"; Filename: "{app}\pl2pl.exe"; Parameters: "test --interactive"; WorkingDir: "{app}"
Name: "{group}\pl2pl"; Filename: "{app}\pl2pl.exe"; WorkingDir: "{userdocs}"
Name: "{group}\pl2pl README"; Filename: "{app}\README.md"
Name: "{group}\{cm:UninstallProgram,pl2pl}"; Filename: "{uninstallexe}"

[Registry]
Root: HKA; Subkey: "{code:EnvKey}"; ValueType: expandsz; ValueName: "Path"; ValueData: "{olddata};{app}"; Tasks: addpath; Check: NeedsPath(); Flags: preservestringtype

[Code]
function EnvKey(Param: String): String;
begin
  if IsAdminInstallMode then
    Result := 'SYSTEM\CurrentControlSet\Control\Session Manager\Environment'
  else
    Result := 'Environment';
end;

function NeedsPath(): Boolean;
var P: String; Root: Integer;
begin
  if IsAdminInstallMode then Root := HKLM else Root := HKCU;
  if not RegQueryStringValue(Root, EnvKey(''), 'Path', P) then P := '';
  Result := Pos(';' + Lowercase(ExpandConstant('{app}')) + ';', ';' + Lowercase(P) + ';') = 0;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var P, A: String; Root, I: Integer;
begin
  if CurUninstallStep <> usPostUninstall then Exit;
  if IsAdminInstallMode then Root := HKLM else Root := HKCU;
  if not RegQueryStringValue(Root, EnvKey(''), 'Path', P) then Exit;
  A := ';' + ExpandConstant('{app}');
  I := Pos(Lowercase(A), Lowercase(P));
  if I > 0 then begin
    Delete(P, I, Length(A));
    RegWriteExpandStringValue(Root, EnvKey(''), 'Path', P);
  end;
end;
