; Classic installer for AirSling. Build it with packaging/build-installer.ps1.
#ifndef AppVersion
  #define AppVersion "0.2.0"
#endif
#define Root "..\.."

[Setup]
AppId={{6F1D2C3B-9E4A-4C1E-8B7A-2D5F3A9C1E44}
AppName=AirSling
AppVersion={#AppVersion}
AppVerName=AirSling {#AppVersion}
AppPublisher=AirSling
VersionInfoVersion={#AppVersion}
DefaultDirName={autopf}\AirSling
DefaultGroupName=AirSling
DisableProgramGroupPage=yes
LicenseFile={#Root}\LICENSE
OutputDir={#Root}\target\installer
OutputBaseFilename=AirSling-Setup-{#AppVersion}
SetupIconFile={#Root}\crates\gui\assets\airsling.ico
UninstallDisplayIcon={app}\AirSling.exe
UninstallDisplayName=AirSling
Compression=lzma2/ultra64
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.17763
; Administrator rights are needed for the firewall rules.
PrivilegesRequired=admin
UsedUserAreasWarning=no
; Restart Manager closes a running AirSling before files are replaced.
CloseApplications=yes
RestartApplications=no

[Languages]
; English first: it is used when the Windows language has no translation.
Name: "english"; MessagesFile: "compiler:Default.isl"
Name: "spanish"; MessagesFile: "compiler:Languages\Spanish.isl"

[CustomMessages]
english.AutoStart=Start AirSling with Windows (minimized, with the receiver on)
spanish.AutoStart=Iniciar AirSling con Windows (minimizado y con el receptor activado)
english.StartupGroup=Startup:
spanish.StartupGroup=Inicio:
english.Firewall=Allowing AirSling in Windows Firewall…
spanish.Firewall=Permitiendo AirSling en el Firewall de Windows…
english.RemoveData=Do you also want to delete AirSling's settings and the paired devices?
spanish.RemoveData=¿Quieres borrar también los ajustes de AirSling y los dispositivos emparejados?

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "autostart"; Description: "{cm:AutoStart}"; GroupDescription: "{cm:StartupGroup}"; Flags: unchecked

[Files]
Source: "{#Root}\target\release\AirSling.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\target\release\airsling-cli.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "{#Root}\NOTICE"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
; Same AppUserModelID as crates/gui/src/notify.rs, so the taskbar and notifications match the shortcuts.
Name: "{autoprograms}\AirSling"; Filename: "{app}\AirSling.exe"; AppUserModelID: "AirSling.App"
Name: "{autodesktop}\AirSling"; Filename: "{app}\AirSling.exe"; AppUserModelID: "AirSling.App"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "AirSling"; \
  ValueData: """{app}\AirSling.exe"" --background"; Tasks: autostart; Flags: uninsdeletevalue
; AirSling writes this key at start-up so Windows can show its notifications.
Root: HKCU; Subkey: "Software\Classes\AppUserModelId\AirSling.App"; Flags: uninsdeletekey dontcreatekey

[Run]
; Inbound rules for the receiver (TCP 7000 plus dynamic TCP/UDP ports) on private and domain networks.
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""AirSling"""; Flags: runhidden; StatusMsg: "{cm:Firewall}"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""AirSling"" dir=in action=allow program=""{app}\AirSling.exe"" enable=yes profile=private,domain"; Flags: runhidden
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""AirSling"" dir=in action=allow program=""{app}\airsling-cli.exe"" enable=yes profile=private,domain"; Flags: runhidden
Filename: "{app}\AirSling.exe"; Description: "{cm:LaunchProgram,AirSling}"; Flags: nowait postinstall skipifsilent

[UninstallRun]
Filename: "{sys}\taskkill.exe"; Parameters: "/IM AirSling.exe /F"; Flags: runhidden; RunOnceId: "StopAirSling"
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""AirSling"""; Flags: runhidden; RunOnceId: "RemoveFirewallRules"

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usPostUninstall then
  begin
    // The app may have registered itself from its own settings page.
    RegDeleteValue(HKEY_CURRENT_USER, 'Software\Microsoft\Windows\CurrentVersion\Run', 'AirSling');
    if not UninstallSilent and
       (MsgBox(CustomMessage('RemoveData'), mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES) then
      DelTree(ExpandConstant('{userappdata}\AirSling'), True, True, True);
  end;
end;
