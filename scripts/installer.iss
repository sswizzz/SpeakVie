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
AppName=SpeakVie
AppVersion={#AppVersion}
AppVerName=SpeakVie v{#AppVersion}
AppPublisher=SswiZz
AppPublisherURL=https://github.com/sswizzz/SpeakVie
DefaultDirName={autopf}\SpeakVie
DefaultGroupName=SpeakVie
AllowNoIcons=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
OutputDir={#OutDir}
OutputBaseFilename=SpeakVie-v{#AppVersion}-Setup
LicenseFile=..\LICENSE
Compression=lzma2/ultra64
SolidCompression=yes
LZMAUseSeparateProcess=yes
LZMANumBlockThreads=4
WizardStyle=modern
DisableProgramGroupPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
UninstallDisplayIcon={app}\SpeakVie.exe

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a &Desktop shortcut"; GroupDescription: "Additional shortcuts:"

[Files]
Source: "{#StageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{autoprograms}\SpeakVie"; Filename: "{app}\SpeakVie.exe"
Name: "{autodesktop}\SpeakVie"; Filename: "{app}\SpeakVie.exe"; Tasks: desktopicon

[Run]
Filename: "{app}\SpeakVie.exe"; Description: "Launch SpeakVie now"; Flags: nowait postinstall skipifsilent
