#ifndef AppVersion
#define AppVersion "1.0.2"
#endif

#ifndef VersionInfo
#define VersionInfo "1.0.2.0"
#endif

#ifndef SourceDir
#define SourceDir "..\dist\Remontyash"
#endif

#ifndef OutputDir
#define OutputDir "..\dist"
#endif

#ifndef AppId
#define AppId "{{D4E7A912-4C3B-4F88-9A21-7E6B3C1D5F04}"
#endif

#ifndef AppNameValue
#define AppNameValue "RemontyashConnect"
#endif

#ifndef OutputBaseName
#define OutputBaseName "RemontyashConnect-Setup-windows-x64"
#endif

[Setup]
AppId={#AppId}
AppName={#AppNameValue}
AppVersion={#AppVersion}
AppPublisher=Remontyash
AppCopyright=Remontyash (GPL-3.0; based on krambovic/Lumen & zapret-kvn)
AppPublisherURL=https://github.com/remontyash/Remontyash
AppSupportURL=https://github.com/remontyash/Remontyash/issues
AppUpdatesURL=https://github.com/remontyash/Remontyash/releases
DefaultDirName={code:GetDefaultDirName}
UsePreviousAppDir=no
DefaultGroupName={#AppNameValue}
UsePreviousGroup=no
DisableProgramGroupPage=yes
OutputDir={#OutputDir}
OutputBaseFilename={#OutputBaseName}
SetupIconFile=..\assets\Remontyash.ico
LicenseFile=..\..\LICENSE
Compression=lzma2/normal
SolidCompression=yes
WizardStyle=modern
MinVersion=10.0.17763
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
PrivilegesRequired=admin
CloseApplications=yes
RestartApplications=no
UninstallDisplayIcon={app}\RemontyashConnect.exe
VersionInfoCompany=Remontyash
VersionInfoDescription={#AppNameValue} installer
VersionInfoProductName={#AppNameValue}
VersionInfoProductVersion={#VersionInfo}
VersionInfoVersion={#VersionInfo}

[Languages]
Name: "russian"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "firewall"; Description: "Добавить правила Брандмауэра Windows для Remontyash и ядер (рекомендуется)"; GroupDescription: "Настройка системы:"
Name: "mesa_opengl"; Description: "Программный рендер OpenGL (Mesa3D) — для чистой Windows / ВМ без видеодрайвера"; GroupDescription: "Оффлайн-совместимость:"; Flags: unchecked

[Files]
Source: "{#SourceDir}\*"; DestDir: "{app}"; Excludes: "zapret\exe\*.sys,core\redist\*,portable"; Flags: ignoreversion recursesubdirs createallsubdirs
Source: "{#SourceDir}\zapret\exe\*.sys"; DestDir: "{app}\zapret\exe"; Flags: ignoreversion restartreplace uninsrestartdelete
Source: "..\core\redist\vc_runtime\*.dll"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\core\redist\mesa\opengl32.dll"; DestDir: "{app}"; Flags: ignoreversion; Check: ShouldInstallMesa
Source: "..\core\redist\mesa\libgallium_wgl.dll"; DestDir: "{app}"; Flags: ignoreversion; Check: ShouldInstallMesa

[Icons]
Name: "{group}\{#AppNameValue}"; Filename: "{app}\RemontyashConnect.exe"; WorkingDir: "{app}"
Name: "{group}\Удалить {#AppNameValue}"; Filename: "{uninstallexe}"
Name: "{commondesktop}\{#AppNameValue}"; Filename: "{app}\RemontyashConnect.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
Root: HKLM; Subkey: "Software\Classes\remontyashconnect"; ValueType: string; ValueName: ""; ValueData: "URL:RemontyashConnect Protocol"; Flags: uninsdeletekey
Root: HKLM; Subkey: "Software\Classes\remontyashconnect"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKLM; Subkey: "Software\Classes\remontyashconnect\DefaultIcon"; ValueType: string; ValueName: ""; ValueData: "{app}\RemontyashConnect.exe,0"
Root: HKLM; Subkey: "Software\Classes\remontyashconnect\shell\open\command"; ValueType: string; ValueName: ""; ValueData: """{app}\RemontyashConnect.exe"" ""%1"""

[Run]
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""RemontyashConnect"""; StatusMsg: "Настройка правил Брандмауэра Windows..."; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""RemontyashConnect"" dir=in action=allow program=""{app}\RemontyashConnect.exe"" enable=yes profile=any"; StatusMsg: "Настройка правил Брандмауэра Windows..."; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""RemontyashConnect"" dir=in action=allow program=""{app}\core\xray.exe"" enable=yes profile=any"; StatusMsg: "Настройка правил Брандмауэра Windows..."; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""RemontyashConnect"" dir=in action=allow program=""{app}\core\sing-box-extended\sing-box.exe"" enable=yes profile=any"; StatusMsg: "Настройка правил Брандмауэра Windows..."; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall add rule name=""RemontyashConnect"" dir=in action=allow program=""{app}\zapret\exe\winws2.exe"" enable=yes profile=any"; StatusMsg: "Настройка правил Брандмауэра Windows..."; Flags: runhidden waituntilterminated; Tasks: firewall
Filename: "{app}\RemontyashConnect.exe"; Description: "Запустить RemontyashConnect"; Flags: nowait postinstall skipifsilent runascurrentuser

[UninstallRun]
Filename: "{sys}\netsh.exe"; Parameters: "advfirewall firewall delete rule name=""RemontyashConnect"""; Flags: runhidden; RunOnceId: "DeleteFirewallRules"
Filename: "{cmd}"; Parameters: "/C schtasks /Delete /TN ""RemontyashConnect"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteStartupTaskConnect"
Filename: "{cmd}"; Parameters: "/C schtasks /Delete /TN ""Remontyash"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteStartupTask"
Filename: "{cmd}"; Parameters: "/C schtasks /Delete /TN ""Lumen KVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupTask1"
Filename: "{cmd}"; Parameters: "/C schtasks /Delete /TN ""LumenKVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupTask2"
Filename: "{cmd}"; Parameters: "/C schtasks /Delete /TN ""lumen-kvn"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupTask3"
Filename: "{cmd}"; Parameters: "/C schtasks /Delete /TN ""Lumen_KVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupTask4"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v ""Remontyash"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteStartupRun"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v ""Lumen KVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupRun1"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v ""LumenKVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupRun2"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v ""lumen-kvn"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupRun3"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Run /v ""Lumen_KVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupRun4"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run /v ""Remontyash"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteStartupApproved"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run /v ""Lumen KVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupApproved1"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run /v ""LumenKVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupApproved2"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run /v ""lumen-kvn"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupApproved3"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run /v ""Lumen_KVN"" /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyStartupApproved4"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Classes\remontyash /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteUrlProtocol"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Classes\remontyash-kvn /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyUrlProtocol"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Classes\AppUserModelId\Remontyash.Remontyash /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteAumid"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Classes\AppUserModelId\Remontyash.RemontyashKVN /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyAumid"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Classes\Applications\LumenKVN.exe /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyApplication"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\LumenKVN.exe /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyAppPath"
Filename: "{cmd}"; Parameters: "/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\Lumen.LumenKVN /F >nul 2>nul"; Flags: runhidden; RunOnceId: "DeleteLegacyNotificationSettings"

[InstallDelete]
Type: files; Name: "{app}\LumenKVN.exe"
Type: files; Name: "{app}\LumenKVN-qml.exe"
Type: files; Name: "{app}\Remontyash.exe"
Type: files; Name: "{app}\assets\LumenKVN.ico"
Type: files; Name: "{app}\assets\LumenKVN.png"
Type: files; Name: "{commondesktop}\Lumen KVN.lnk"
Type: files; Name: "{commondesktop}\LumenKVN.lnk"
Type: files; Name: "{commondesktop}\lumen-kvn.lnk"
Type: files; Name: "{commondesktop}\Lumen_KVN.lnk"
Type: files; Name: "{commondesktop}\Remontyash.lnk"
Type: filesandordirs; Name: "{commonprograms}\Lumen KVN"
Type: filesandordirs; Name: "{commonprograms}\LumenKVN"
Type: filesandordirs; Name: "{commonprograms}\lumen-kvn"
Type: filesandordirs; Name: "{commonprograms}\Lumen_KVN"

[Code]
var
  PreviousInstallDir: String;

function IsWindowsSandbox: Boolean;
begin
  Result := CompareText(GetUserNameString(), 'WDAGUtilityAccount') = 0;
end;

function ShouldInstallMesa: Boolean;
begin
  Result := IsWindowsSandbox or WizardIsTaskSelected('mesa_opengl');
end;

function HasLegacyInstallName(const Dir: String): Boolean;
var
  NormalizedDir: String;
  Leaf: String;
begin
  NormalizedDir := RemoveBackslashUnlessRoot(Dir);
  Leaf := ExtractFileName(NormalizedDir);
  Result :=
    (CompareText(Leaf, 'Lumen KVN') = 0) or
    (CompareText(Leaf, 'LumenKVN') = 0) or
    (CompareText(Leaf, 'lumen-kvn') = 0) or
    (CompareText(Leaf, 'Lumen_KVN') = 0) or
    (CompareText(NormalizedDir, 'C:\Program') = 0);
end;

function IsLegacyInstallDirectory(const Dir: String): Boolean;
var
  NormalizedDir: String;
begin
  NormalizedDir := RemoveBackslashUnlessRoot(Dir);
  Result := HasLegacyInstallName(NormalizedDir) and
    (FileExists(AddBackslash(NormalizedDir) + 'LumenKVN.exe') or
     FileExists(AddBackslash(NormalizedDir) + 'Lumen.exe'));
end;

function ReadRegisteredInstallDir(): String;
begin
  Result := '';
  if not RegQueryStringValue(HKLM64, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{D4E7A912-4C3B-4F88-9A21-7E6B3C1D5F04}_is1', 'InstallLocation', Result) then
    if not RegQueryStringValue(HKLM64, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{9B0BE72A-7D80-4D43-9871-3A5F0DA0D9C6}_is1', 'InstallLocation', Result) then
      if not RegQueryStringValue(HKLM32, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{9B0BE72A-7D80-4D43-9871-3A5F0DA0D9C6}_is1', 'InstallLocation', Result) then
        if not RegQueryStringValue(HKCU, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\{9B0BE72A-7D80-4D43-9871-3A5F0DA0D9C6}_is1', 'InstallLocation', Result) then
          if not RegQueryStringValue(HKLM64, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\LumenKVN_is1', 'InstallLocation', Result) then
            if not RegQueryStringValue(HKLM32, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\LumenKVN_is1', 'InstallLocation', Result) then
              RegQueryStringValue(HKCU, 'SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\LumenKVN_is1', 'InstallLocation', Result);
end;

function GetDefaultDirName(Param: String): String;
var
  RegisteredDir: String;
begin
  RegisteredDir := ReadRegisteredInstallDir();
  if (RegisteredDir <> '') and not HasLegacyInstallName(RegisteredDir) then
    Result := RegisteredDir
  else
    Result := ExpandConstant('{commonpf64}\RemontyashConnect');
end;

procedure UseCanonicalInstallDir;
begin
  if HasLegacyInstallName(WizardDirValue) then
    WizardForm.DirEdit.Text := ExpandConstant('{commonpf64}\RemontyashConnect');
end;

procedure InitializeWizard;
begin
  { /DIR from the pre-rename updater is already reflected by the wizard. }
  UseCanonicalInstallDir;
end;

procedure CurPageChanged(CurPageID: Integer);
var
  I: Integer;
begin
  if (CurPageID = wpSelectTasks) and IsWindowsSandbox then
  begin
    for I := 0 to WizardForm.TasksList.Items.Count - 1 do
    begin
      if Pos('Mesa3D', WizardForm.TasksList.Items[I]) > 0 then
        WizardForm.TasksList.Checked[I] := True;
    end;
  end;
end;

function NextButtonClick(CurPageID: Integer): Boolean;
begin
  if CurPageID = wpSelectDir then
    UseCanonicalInstallDir;
  Result := True;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  { Silent/very-silent updates do not visit the visible directory page. }
  UseCanonicalInstallDir;
  Result := '';
end;

function InitializeSetup(): Boolean;
begin
  PreviousInstallDir := ReadRegisteredInstallDir();
  if not IsLegacyInstallDirectory(PreviousInstallDir) then
    PreviousInstallDir := '';
  Result := True;
end;

procedure CleanLegacySystemEntries;
var
  ResultCode: Integer;
begin
  { Leave legacy startup state intact until the new application starts.  Its
    startup migration reads StartupApproved first, preserves an explicitly
    disabled entry, then re-registers the canonical Lumen command. }
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKCU\Software\Classes\remontyash-kvn /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKCU\Software\Classes\AppUserModelId\Remontyash.RemontyashKVN /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKCU\Software\Classes\Applications\LumenKVN.exe /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\App Paths\LumenKVN.exe /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKCU\Software\Microsoft\Windows\CurrentVersion\Notifications\Settings\Lumen.LumenKVN /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKLM\Software\Classes\remontyash-kvn /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKLM\Software\Classes\AppUserModelId\Remontyash.RemontyashKVN /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKLM\Software\Classes\Applications\LumenKVN.exe /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKLM\Software\Microsoft\Windows\CurrentVersion\App Paths\LumenKVN.exe /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKLM\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\LumenKVN_is1 /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKLM\SOFTWARE\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\LumenKVN_is1 /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
  Exec(ExpandConstant('{cmd}'), '/C reg delete HKCU\SOFTWARE\Microsoft\Windows\CurrentVersion\Uninstall\LumenKVN_is1 /F >nul 2>nul', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);
end;

procedure StopZapretDrivers;
begin
  { Do not stop/delete shared WinDivert services or kill other clients by name.
    Restart Manager and the per-file restartreplace flags handle locked files. }
  CleanLegacySystemEntries;
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    StopZapretDrivers;
  { Preserve the previous install directory: it may contain a portable profile
    which has not yet been imported/unlocked by the new application. }
end;
