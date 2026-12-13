; Sudomail's Windows installer (Inno Setup 6). CI builds it after the release build:
;
;   ISCC /DAppVersion=0.1.26 /DSourceDir=<folder with sudomail.exe and the WebView2 setup> windows\installer.iss
;
; It installs for the signed-in user only, in %LOCALAPPDATA%\Programs\Sudomail: no
; administrator password, and an update can run it again quietly (/VERYSILENT, and
; /RELAUNCH=1 to open Sudomail after). Mail and settings live elsewhere (%APPDATA%\Sudomail)
; and stay when Sudomail is uninstalled.

#ifndef AppVersion
  #error Pass the version: /DAppVersion=x.y.z
#endif
#ifndef SourceDir
  #error Pass the folder with sudomail.exe: /DSourceDir=...
#endif

[Setup]
; Never change: Windows knows the installed Sudomail by it (updates, uninstall).
AppId={{EA2C3455-42BF-4AAB-B57E-AB229B114049}
AppName=Sudomail
AppVersion={#AppVersion}
AppVerName=Sudomail {#AppVersion}
AppPublisher=Sudomail
AppPublisherURL=https://sudomail.app
AppSupportURL=https://sudomail.app
VersionInfoVersion={#AppVersion}
VersionInfoProductName=Sudomail
VersionInfoDescription=Sudomail Setup
; This user only: no UAC prompt, installed under %LOCALAPPDATA%\Programs.
PrivilegesRequired=lowest
DefaultDirName={autopf}\Sudomail
DisableDirPage=yes
DisableProgramGroupPage=yes
DisableReadyPage=yes
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
WizardStyle=modern
SetupIconFile=..\assets\windows\sudomail.ico
UninstallDisplayIcon={app}\sudomail.exe
UninstallDisplayName=Sudomail
OutputDir=..\target\installer
OutputBaseFilename=Sudomail-Setup-{#AppVersion}
Compression=lzma2/max
SolidCompression=yes
; A running Sudomail is asked to quit before its files are replaced (it quits on close).
CloseApplications=yes
RestartApplications=no

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked

[Files]
Source: "{#SourceDir}\sudomail.exe"; DestDir: "{app}"; Flags: ignoreversion
; The assistants' helper (src/bin/sudomail-mcp.rs), started by assistants from here.
Source: "{#SourceDir}\sudomail-mcp.exe"; DestDir: "{app}"; Flags: ignoreversion
; Microsoft's WebView2 installer, run only on a PC without WebView2 (a few Windows 10s).
Source: "{#SourceDir}\MicrosoftEdgeWebview2Setup.exe"; DestDir: "{tmp}"; Flags: deleteafterinstall; Check: NeedsWebView2

[Icons]
; The id Windows knows Sudomail's toasts and taskbar button by (src/notify_windows.rs).
Name: "{autoprograms}\Sudomail"; Filename: "{app}\sudomail.exe"; AppUserModelID: "com.sudomail.app"
Name: "{autodesktop}\Sudomail"; Filename: "{app}\sudomail.exe"; AppUserModelID: "com.sudomail.app"; Tasks: desktopicon

[Registry]
; Sudomail writes these itself at start (its toasts' name and icon, and the sudomail: link a
; toast opens); listed here so uninstalling takes them away.
Root: HKCU; Subkey: "Software\Classes\sudomail"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\com.sudomail.app"; Flags: uninsdeletekey

[Run]
Filename: "{tmp}\MicrosoftEdgeWebview2Setup.exe"; Parameters: "/silent /install"; StatusMsg: "Installing Microsoft Edge WebView2..."; Check: NeedsWebView2; Flags: waituntilterminated
Filename: "{app}\sudomail.exe"; Description: "Open Sudomail"; Flags: nowait postinstall skipifsilent
; An update Sudomail runs quietly once it has quit (src/update_windows.rs): /RELAUNCH=1 when
; the person asked to restart into the new version.
Filename: "{app}\sudomail.exe"; Flags: nowait; Check: RelaunchAsked

[Code]
// Emails and the message editor are drawn by WebView2. Windows 11 has it; it is looked
// up where its installer records it, for the machine and for this user.
const
  WebView2Key = 'Microsoft\EdgeUpdate\Clients\{F3017226-FE2A-4295-8BDF-00C3A9A7E4C5}';

function HasWebView2(Root: Integer; Key: String): Boolean;
var
  Version: String;
begin
  Result := RegQueryStringValue(Root, Key, 'pv', Version) and (Version <> '') and (Version <> '0.0.0.0');
end;

function RelaunchAsked: Boolean;
begin
  Result := ExpandConstant('{param:RELAUNCH|0}') = '1';
end;

function NeedsWebView2: Boolean;
begin
  Result := not (HasWebView2(HKLM, 'SOFTWARE\WOW6432Node\' + WebView2Key)
    or HasWebView2(HKLM, 'SOFTWARE\' + WebView2Key)
    or HasWebView2(HKCU, 'Software\' + WebView2Key));
end;
