[Setup]
AppId=MiScenes.Xiaomi.2717.32B8
AppName=MiScenes
AppVersion=0.14 Beta 7
AppVerName=MiScenes 0.14 Beta 7
UninstallDisplayName=MiScenes
VersionInfoVersion=0.14.0.7
DefaultDirName={localappdata}\Programs\MiScenes
DisableDirPage=yes
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64
MinVersion=10.0.17763
WizardStyle=modern
OutputDir=..
OutputBaseFilename=MiScenes-Setup-0.14-beta.7-x64
SetupIconFile=..\App\MiScenes-Fluent.ico
UninstallDisplayIcon={app}\App\MiScenes.exe
Compression=lzma2
SolidCompression=yes
CloseApplications=no
RestartApplications=no
AppMutex=Local\MiScenes_2717_32B8_v1
InfoBeforeFile=..\PRIVACY.txt
[Languages]
Name: "zh"; MessagesFile: "ChineseSimplified.isl"
[Tasks]
Name: "desktop"; Description: "创建桌面快捷方式"
[Files]
Source: "..\App\*"; DestDir: "{app}\App"; Excludes: "scenes.json"; Flags: ignoreversion
Source: "..\App\scenes.json"; DestDir: "{app}\App"; Flags: onlyifdoesntexist uninsneveruninstall
Source: "..\Drivers\*"; DestDir: "{app}\Drivers"; Flags: recursesubdirs ignoreversion
Source: "..\BindRemote.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\Guide.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "MiScenesLauncher.exe"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{userprograms}\MiScenes\MiScenes"; Filename: "{app}\MiScenesLauncher.exe"
Name: "{userprograms}\MiScenes\Setup and Repair"; Filename: "{app}\MiScenesLauncher.exe"; Parameters: "--bind"
Name: "{userprograms}\MiScenes\User Guide"; Filename: "{sys}\notepad.exe"; Parameters: """{app}\Guide.md"""
Name: "{userdesktop}\MiScenes"; Filename: "{app}\MiScenesLauncher.exe"; Tasks: desktop
[Run]
Filename: "{app}\MiScenesLauncher.exe"; Description: "启动并检测遥控器，按需确认安装 Quarbor 驱动"; Flags: postinstall nowait skipifsilent
[Code]
function InitializeSetup(): Boolean;
var v: Cardinal;
begin
  Result := RegQueryDWordValue(HKLM64,'SOFTWARE\Microsoft\NET Framework Setup\NDP\v4\Full','Release',v) and (v>=528040);
  if not Result then MsgBox('请安装 .NET Framework 4.8 或更高版本后再运行。',mbError,MB_OK);
end;
procedure CurUninstallStepChanged(step: TUninstallStep);
var val: String;
begin
 if step=usUninstall then
 if RegQueryStringValue(HKCU,'Software\Microsoft\Windows\CurrentVersion\Run','MiScenes',val) then
 if Pos(Lowercase(ExpandConstant('{app}\App\MiScenes.exe')),Lowercase(val))>0 then
 RegDeleteValue(HKCU,'Software\Microsoft\Windows\CurrentVersion\Run','MiScenes');
end;
