#ifndef AppVersion
#define AppVersion "0.3.0"
#endif
#ifndef AppIdentity
#define AppIdentity "DevToolbox.Desktop"
#endif
#ifndef AppDisplayName
#define AppDisplayName "Dev Toolbox"
#endif
#ifndef OutputName
#define OutputName "DevToolbox-Setup-" + AppVersion + "-x64"
#endif
[Setup]
AppId={#AppIdentity}
AppName={#AppDisplayName}
AppVersion={#AppVersion}
AppPublisher=Dev Toolbox
AppComments=原生开发工具箱
DefaultDirName={localappdata}\Programs\DevToolbox
DefaultGroupName={#AppDisplayName}
DisableProgramGroupPage=yes
DisableDirPage=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
SetupIconFile=..\..\apps\desktop\resources\dev-toolbox-icon.ico
UninstallDisplayIcon={app}\DevToolbox.exe
VersionInfoVersion={#AppVersion}.0
VersionInfoDescription=Dev Toolbox Installer
OutputDir=..\..\dist\installer
OutputBaseFilename={#OutputName}
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
SetupLogging=no
CloseApplications=no
RestartApplications=no
UsePreviousAppDir=yes
Uninstallable=yes
AllowUNCPath=no
AllowNetworkDrive=no
[Languages]
Name: "chinesesimp"; MessagesFile: "Languages\ChineseSimplified.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"
[CustomMessages]
chinesesimp.DesktopShortcut=创建桌面快捷方式
chinesesimp.RunApp=立即打开 Dev Toolbox
english.DesktopShortcut=Create a desktop shortcut
english.RunApp=Open Dev Toolbox
[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopShortcut}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
[Files]
Source: "..\..\dist\windows\DevToolbox.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\apps\desktop\resources\dev-toolbox-icon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\installer\windows\INSTALL-NOTES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\dist\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion recursesubdirs createallsubdirs
[Icons]
Name: "{group}\Dev Toolbox"; Filename: "{app}\DevToolbox.exe"; WorkingDir: "{app}"; IconFilename: "{app}\DevToolbox.exe"
Name: "{autodesktop}\Dev Toolbox"; Filename: "{app}\DevToolbox.exe"; WorkingDir: "{app}"; IconFilename: "{app}\DevToolbox.exe"; Tasks: desktopicon
[Run]
Filename: "{app}\DevToolbox.exe"; Description: "{cm:RunApp}"; Flags: nowait postinstall skipifsilent unchecked
