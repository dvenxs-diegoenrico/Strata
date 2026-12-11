[Setup]
AppId={{5A7616DF-A94C-479D-A26F-36D88498E108}
AppName=Strata Demo
AppVersion={#StrataVersion}
DefaultDirName={localappdata}\Programs\Strata Demo
DefaultGroupName=Strata Demo
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputBaseFilename=Strata-Demo-{#StrataVersion}-Setup-Windows-x64
UninstallDisplayIcon={app}\strata-native.exe
WizardStyle=modern
Compression=lzma2
SolidCompression=yes

[Languages]
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Files]
Source: "{#StrataTarget}\release\strata-native.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\..\..\assets\fonts\OFL.txt"; DestDir: "{app}\Licenses"; DestName: "Atkinson-Hyperlegible-OFL.txt"; Flags: ignoreversion
Source: "{#StrataTarget}\strata-notices\*"; DestDir: "{app}\Licenses"; Flags: ignoreversion recursesubdirs skipifsourcedoesntexist

[Icons]
Name: "{group}\Strata Demo"; Filename: "{app}\strata-native.exe"

[Run]
Filename: "{app}\strata-native.exe"; Description: "Abrir Strata Demo"; Flags: nowait postinstall skipifsilent
