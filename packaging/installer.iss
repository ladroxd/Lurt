; LurtSetup.exe. Built by packaging\build.ps1, which passes AppVersion, AppExe,
; Bootstrapper (Microsoft's WebView2 installer) and OutDir.
;
; Installs for the current user only: no admin rights, and Lurt's own updater can
; replace Lurt.exe.

[Setup]
AppId={{7E1B6C0A-4B0E-4E0B-9C57-2D9A1F6B8C31}
AppName=Lurt
AppVersion={#AppVersion}
AppPublisher=ladroxd
AppPublisherURL=https://github.com/ladroxd/Lurt
DefaultDirName={localappdata}\Programs\Lurt
DisableProgramGroupPage=yes
DisableDirPage=auto
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#OutDir}
OutputBaseFilename=LurtSetup
SetupIconFile=..\assets\lurt.ico
UninstallDisplayIcon={app}\Lurt.exe
Compression=lzma2
SolidCompression=yes
WizardStyle=modern
CloseApplications=yes

[Tasks]
Name: "desktopicon"; Description: "Create a &desktop shortcut"; Flags: unchecked

[Files]
Source: "{#AppExe}"; DestDir: "{app}"; DestName: "Lurt.exe"; Flags: ignoreversion
Source: "{#Bootstrapper}"; DestName: "MicrosoftEdgeWebview2Setup.exe"; Flags: dontcopy

[Icons]
Name: "{autoprograms}\Lurt"; Filename: "{app}\Lurt.exe"
Name: "{autodesktop}\Lurt"; Filename: "{app}\Lurt.exe"; Tasks: desktopicon

; Lurt lists itself as a browser when you ask it to (src\defaults.rs). Setup writes
; none of this, but the uninstaller takes it away.
[Registry]
Root: HKCU; Subkey: "Software\Clients\StartMenuInternet\Lurt"; Flags: dontcreatekey uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\LurtURL"; Flags: dontcreatekey uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\LurtHTML"; Flags: dontcreatekey uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\LurtPDF"; Flags: dontcreatekey uninsdeletekey
Root: HKCU; Subkey: "Software\RegisteredApplications"; ValueName: "Lurt"; ValueType: none; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.htm\OpenWithProgids"; ValueName: "LurtHTML"; ValueType: none; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.html\OpenWithProgids"; ValueName: "LurtHTML"; ValueType: none; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.shtml\OpenWithProgids"; ValueName: "LurtHTML"; ValueType: none; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.xhtml\OpenWithProgids"; ValueName: "LurtHTML"; ValueType: none; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.svg\OpenWithProgids"; ValueName: "LurtHTML"; ValueType: none; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.url\OpenWithProgids"; ValueName: "LurtHTML"; ValueType: none; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.webloc\OpenWithProgids"; ValueName: "LurtHTML"; ValueType: none; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\Classes\.pdf\OpenWithProgids"; ValueName: "LurtPDF"; ValueType: none; Flags: dontcreatekey uninsdeletevalue

[Run]
Filename: "{app}\Lurt.exe"; Description: "Start Lurt"; Flags: nowait postinstall skipifsilent

[Code]
const
  Client = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

// Microsoft's documented check: a version other than 0.0.0.0, for the PC or the user.
function HasVersion(Root: Integer; Key: String): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root, Key, 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

function HasWebView2: Boolean;
begin
  Result := HasVersion(HKLM32, 'SOFTWARE\' + Client) or HasVersion(HKCU, 'Software\' + Client);
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Code: Integer;
begin
  if (CurStep = ssPostInstall) and not HasWebView2 then
  begin
    WizardForm.StatusLabel.Caption := 'Installing the Microsoft WebView2 Runtime...';
    ExtractTemporaryFile('MicrosoftEdgeWebview2Setup.exe');
    if not Exec(ExpandConstant('{tmp}\MicrosoftEdgeWebview2Setup.exe'), '/silent /install', '',
      SW_HIDE, ewWaitUntilTerminated, Code) or not HasWebView2 then
      SuppressibleMsgBox('Lurt is installed, but the Microsoft WebView2 Runtime could not be installed ' +
        '(it needs an internet connection). Get it from ' +
        'https://developer.microsoft.com/microsoft-edge/webview2/', mbError, MB_OK, IDOK);
  end;
end;
