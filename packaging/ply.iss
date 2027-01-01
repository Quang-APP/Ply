#ifndef AppVersion
  #error AppVersion is required
#endif
[Setup]
AppId={{0290A581-EBF2-423D-B3C3-33767C563DAB}
AppName=Ply
AppVersion={#AppVersion}
AppPublisher=Quang-APP
DefaultDirName={localappdata}\Programs\Ply
DefaultGroupName=Ply
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=ply-{#AppVersion}-windows-x86_64-setup
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
UninstallDisplayIcon={app}\ply.ico
SetupIconFile=windows\ply.ico
CloseApplications=yes
RestartApplications=no
[Files]
Source: "..\target\release\ply.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "windows\ply.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\DESIGN.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\RUNTIME.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THIRD_PARTY.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\assets\fonts\OFL-Bricolage.txt"; DestDir: "{app}\assets\fonts"; Flags: ignoreversion
Source: "..\assets\course\Klea-LICENSE.md"; DestDir: "{app}\assets\course"; Flags: ignoreversion
Source: "..\assets\course\Klea-ATTRIBUTION.txt"; DestDir: "{app}\assets\course"; Flags: ignoreversion
Source: "..\assets\course\private-art\Alien-LICENSE.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\assets\course\private-art\Owl-LICENSE.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\assets\course\private-art\Speedy-LICENSE.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\assets\course\private-art\Goblins-LICENSE.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\assets\course\private-art\Mix-and-match-LICENSE.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\assets\course\private-art\Windmill-LICENSE.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\assets\course\private-art\Vine-LICENSE.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\assets\course\private-art\Coin-LICENSE.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
Source: "..\assets\course\private-art\ATTRIBUTION.txt"; DestDir: "{app}\assets\course\private-art"; Flags: ignoreversion skipifsourcedoesntexist
[Icons]
Name: "{userprograms}\Ply"; Filename: "{app}\ply.exe"; WorkingDir: "{app}"; IconFilename: "{app}\ply.ico"
[Run]
Filename: "{app}\ply.exe"; Description: "Launch Ply"; Flags: nowait postinstall skipifsilent
