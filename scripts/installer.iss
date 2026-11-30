#ifndef AppVersion
  #define AppVersion "1.1.0"
#endif
#ifndef StageDir
  #define StageDir "..\dist\stage"
#endif
#ifndef OutDir
  #define OutDir "..\dist"
#endif

[Setup]
AppId={{8F9C2E31-5E8E-4A3F-9A41-61E8C02B1100}
AppName=VieVoice Studio
AppVersion={#AppVersion}
AppVerName=VieVoice Studio v{#AppVersion}
AppPublisher=SswiZz
AppPublisherURL=https://github.com/sswizzz/vievoice-studio
DefaultDirName={autopf}\VieVoice Studio
DefaultGroupName=VieVoice Studio
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#OutDir}
OutputBaseFilename=VieVoice-Studio-v{#AppVersion}-Setup
Compression=lzma2/ultra64
SolidCompression=yes
LZMAUseSeparateProcess=yes
LZMANumBlockThreads=4
WizardStyle=modern
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\VieVoice-Studio.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &Desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\VieVoice Studio"; Filename: "{app}\VieVoice-Studio.exe"
Name: "{autodesktop}\VieVoice Studio"; Filename: "{app}\VieVoice-Studio.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\VieVoice-Studio.exe"; Description: "Launch VieVoice Studio now"; Flags: nowait postinstall skipifsilent
