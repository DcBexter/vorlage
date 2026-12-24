; ISCC /DVersion=0.1.0 packaging\windows.iss
#ifndef Version
  #error Version fehlt: ISCC /DVersion=x.y.z
#endif

[Setup]
AppId={{00000000-0000-0000-0000-000000000000}
AppName=Mein Tool
AppVersion={#Version}
AppPublisher=DcBexter
AppPublisherURL=https://github.com/DcBexter/mein-tool
DefaultDirName={autopf}\Mein Tool
; nur beim ersten Mal fragen, danach bleibt der gewählte Ordner
DisableDirPage=auto
DisableProgramGroupPage=yes
; ohne Administratorrechte in das eigene Konto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
SetupIconFile=icon.ico
UninstallDisplayName=Mein Tool
UninstallDisplayIcon={app}\Mein Tool.exe
OutputDir=..\dist
OutputBaseFilename=Mein-Tool-Setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern

[Languages]
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "en"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "..\target\release\mein-tool.exe"; DestDir: "{app}"; DestName: "Mein Tool.exe"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\target\LIZENZEN.txt"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Mein Tool"; Filename: "{app}\Mein Tool.exe"
Name: "{autodesktop}\Mein Tool"; Filename: "{app}\Mein Tool.exe"

[Run]
Filename: "{app}\Mein Tool.exe"; Description: "{cm:LaunchProgram,Mein Tool}"; Flags: nowait postinstall skipifsilent
