#define AppName "Butter"
#define AppVersion "0.1.0"
#define AppPublisher "PrathamRanka"
#define AppExeName "butter-app.exe"

[Setup]
AppId={{8B8A2E69-5D7A-4B8A-9F45-1A9C4B9E3F10}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={autopf}\Butter
DefaultGroupName=Butter
UninstallDisplayIcon={app}\{#AppExeName}
OutputDir=..\dist
OutputBaseFilename=Butter-Setup-{#AppVersion}-x64
ArchitecturesAllowed=x64
ArchitecturesInstallIn64BitMode=x64
PrivilegesRequired=admin
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
DisableProgramGroupPage=yes
CloseApplications=yes
RestartApplications=no

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Additional shortcuts:"; Flags: unchecked

[Files]
Source: "..\target\release\{#AppExeName}"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{group}\Butter"; Filename: "{app}\{#AppExeName}"
Name: "{autodesktop}\Butter"; Filename: "{app}\{#AppExeName}"; Tasks: desktopicon

[Run]
Filename: "{app}\{#AppExeName}"; Description: "Launch Butter"; Flags: postinstall nowait skipifsilent

[UninstallDelete]
; The user's preferences in %APPDATA%\Butter are intentionally preserved.
