; Inno Setup script for Harmonicon — produces a Windows setup .exe.
;
; Built in CI; compile with (paths/version passed in):
;   ISCC.exe /DMyAppVersion=1.2.3 /DStageDir="C:\path\to\stage" packaging\windows\harmonicon.iss
;
; The `stage` directory must contain: harmonicon.exe, icon.ico, LICENSE.txt, and
; an `assets\` folder and `instrument-icons\` containing the shortcut icons.

#ifndef MyAppVersion
  #define MyAppVersion "0.0.0"
#endif
#ifndef StageDir
  #define StageDir "stage"
#endif

#define MyAppName "Harmonicon"
#define MyAppPublisher "Tomaz Canabrava"
#define MyAppURL "https://github.com/tcanabrava/orin"
#define MyAppExeName "harmonicon.exe"

[Setup]
; Stable application identity (do not change between releases).
AppId={{5DC03E3A-1D75-44B1-8769-1289FCBF5780}
AppName={#MyAppName}
AppVersion={#MyAppVersion}
AppPublisher={#MyAppPublisher}
AppPublisherURL={#MyAppURL}
AppSupportURL={#MyAppURL}/issues
DefaultDirName={autopf}\{#MyAppName}
DefaultGroupName={#MyAppName}
DisableProgramGroupPage=yes
LicenseFile={#StageDir}\LICENSE.txt
OutputDir=installer
OutputBaseFilename=harmonicon-setup-{#MyAppVersion}
SetupIconFile={#StageDir}\icon.ico
UninstallDisplayIcon={app}\icon.ico
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
; 64-bit only (matches the x86_64-pc-windows-msvc build).
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#StageDir}\{#MyAppExeName}"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\icon.ico"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#StageDir}\instrument-icons\*.ico"; DestDir: "{app}\instrument-icons"; Flags: ignoreversion
; Game data sits next to the exe so Bevy finds `assets/` from the executable dir.
Source: "{#StageDir}\assets\*"; DestDir: "{app}\assets"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
; WorkingDir = {app} is important: the game reads some asset files relative to the
; working directory, so shortcuts must launch from the install folder.
Name: "{group}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\icon.ico"
Name: "{group}\{cm:UninstallProgram,{#MyAppName}}"; Filename: "{uninstallexe}"
Name: "{autodesktop}\{#MyAppName}"; Filename: "{app}\{#MyAppExeName}"; WorkingDir: "{app}"; IconFilename: "{app}\icon.ico"; Tasks: desktopicon

Name: "{group}\{#MyAppName} for Harmonica"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument harmonica"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\harmonica.ico"
Name: "{group}\{#MyAppName} for Guitar"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument guitar"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\guitar.ico"
Name: "{group}\{#MyAppName} for Bass"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument bass"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\bass.ico"
Name: "{group}\{#MyAppName} for Cavaquinho"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument cavaquinho"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\cavaquinho.ico"
Name: "{group}\{#MyAppName} for Piano"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument piano"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\piano.ico"
Name: "{group}\{#MyAppName} for Flute"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument flute"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\flute.ico"
Name: "{group}\{#MyAppName} for Clarinet"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument clarinet"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\clarinet.ico"
Name: "{group}\{#MyAppName} for Violin"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument violin"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\violin.ico"
Name: "{group}\{#MyAppName} for Viola"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument viola"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\viola.ico"
Name: "{group}\{#MyAppName} for Voice"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument voice"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\voice.ico"
Name: "{autodesktop}\{#MyAppName} for Harmonica"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument harmonica"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\harmonica.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Guitar"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument guitar"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\guitar.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Bass"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument bass"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\bass.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Cavaquinho"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument cavaquinho"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\cavaquinho.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Piano"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument piano"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\piano.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Flute"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument flute"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\flute.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Clarinet"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument clarinet"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\clarinet.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Violin"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument violin"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\violin.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Viola"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument viola"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\viola.ico"; Tasks: desktopicon
Name: "{autodesktop}\{#MyAppName} for Voice"; Filename: "{app}\{#MyAppExeName}"; Parameters: "--instrument voice"; WorkingDir: "{app}"; IconFilename: "{app}\instrument-icons\voice.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\{#MyAppExeName}"; Description: "{cm:LaunchProgram,{#MyAppName}}"; WorkingDir: "{app}"; Flags: nowait postinstall skipifsilent
