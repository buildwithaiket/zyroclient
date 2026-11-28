#define MyAppName "Zyro Client"
#define MyAppPublisher "Zyro Client"
#define MyAppExeName "zyro-client.exe"
[Setup]
AppId={{7B51C5D7-52D4-4DA8-A83E-4F4B52C9D31A}
AppName={#MyAppName}
AppVersion={#AppVersion}
AppPublisher={#MyAppPublisher}
DefaultDirName={autopf}\Zyro Client
DefaultGroupName=Zyro Client
UninstallDisplayIcon={app}\{#MyAppExeName}
OutputDir=..\..\dist
OutputBaseFilename=Zyro-Client-Windows-x64-Setup
SetupIconFile=..\..\resources\app-icon.ico
ArchitecturesInstallIn64BitMode=x64
ArchitecturesAllowed=x64
PrivilegesRequired=lowest
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
[Files]
Source: "..\..\target\x86_64-pc-windows-msvc\release\zyro-client.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\resources\app-icon.ico"; DestDir: "{app}"; Flags: ignoreversion
[Icons]
Name: "{group}\Zyro Client"; Filename: "{app}\{#MyAppExeName}"
Name: "{autodesktop}\Zyro Client"; Filename: "{app}\{#MyAppExeName}"; Tasks: desktopicon
[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional icons:"; Flags: unchecked
[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "Launch Zyro Client"; Flags: postinstall nowait skipifsilent
