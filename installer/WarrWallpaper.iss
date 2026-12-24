#define AppName "WarrWallpaper"
#define AppVersion "0.1.4"
#define AppPublisher "Minato Dev7"

[Setup]
AppId={{63BA71B2-8A04-4ED0-A98F-A6D5E17728F7}
AppName={#AppName}
AppVersion={#AppVersion}
AppPublisher={#AppPublisher}
DefaultDirName={localappdata}\Programs\WarrWallpaper
DefaultGroupName=WarrWallpaper
DisableProgramGroupPage=yes
DisableWelcomePage=yes
DisableReadyMemo=yes
DisableDirPage=yes
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
OutputDir=..\dist
OutputBaseFilename=WarrWallpaper-Setup
SetupIconFile=..\assets\brand\warrwallpaper_app.ico
UninstallDisplayIcon={app}\warrwallpaper-studio.exe
WizardStyle=modern
MinVersion=10.0.17763
Compression=lzma2
SolidCompression=yes
CloseApplications=yes
CloseApplicationsFilter=*.exe
RestartApplications=no
SetupLogging=yes
Uninstallable=yes
VersionInfoDescription=WarrWallpaper Setup
VersionInfoProductName=WarrWallpaper
VersionInfoProductVersion={#AppVersion}

[Tasks]
Name: "desktopicon"; Description: "{cm:CreateDesktopIcon}"; GroupDescription: "{cm:AdditionalIcons}"; Flags: unchecked
Name: "startup"; Description: "Start WarrWallpaper automatically with Windows"; Flags: checkedonce

[Files]
Source: "..\dist\WarrWallpaper-Release\warrwallpaper-daemon.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\warrwallpaper-studio.exe"; DestDir: "{app}"; Flags: ignoreversion
#ifdef IncludeDxc
Source: "..\dist\WarrWallpaper-Release\tools\dxc\dxc.exe"; DestDir: "{app}\tools\dxc"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\tools\dxc\dxcompiler.dll"; DestDir: "{app}\tools\dxc"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\tools\dxc\LICENCE-MIT.txt"; DestDir: "{app}\tools\dxc"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\tools\dxc\LICENSE-LLVM.txt"; DestDir: "{app}\tools\dxc"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\tools\dxc\LICENSE-MS.txt"; DestDir: "{app}\tools\dxc"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\tools\dxc\LICENSE.TXT"; DestDir: "{app}\tools\dxc"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\tools\dxc\ThirdPartyNotices.txt"; DestDir: "{app}\tools\dxc"; Flags: ignoreversion
#endif
Source: "..\dist\WarrWallpaper-Release\LICENSE"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\THIRD-PARTY-NOTICES.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\shaders\examples\anime_multiverse.hlsl"; DestDir: "{app}\shaders\examples"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\shaders\examples\nebula_drift.hlsl"; DestDir: "{app}\shaders\examples"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\shaders\examples\synthwave_grid.hlsl"; DestDir: "{app}\shaders\examples"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\shaders\examples\warrwallpaper_redshift.hlsl"; DestDir: "{app}\shaders\examples"; Flags: ignoreversion
Source: "..\dist\WarrWallpaper-Release\shaders\examples\*.spv"; DestDir: "{app}\shaders\examples"; Flags: ignoreversion skipifsourcedoesntexist

[Icons]
Name: "{autoprograms}\WarrWallpaper"; Filename: "{app}\warrwallpaper-studio.exe"; WorkingDir: "{app}"
Name: "{autodesktop}\WarrWallpaper"; Filename: "{app}\warrwallpaper-studio.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Run]
Filename: "{app}\warrwallpaper-daemon.exe"; Parameters: "--enable-startup"; Tasks: startup; Flags: runhidden waituntilterminated
Filename: "{app}\warrwallpaper-daemon.exe"; WorkingDir: "{app}"; Flags: nowait skipifnotsilent
Filename: "{app}\warrwallpaper-studio.exe"; Description: "Launch WarrWallpaper"; WorkingDir: "{app}"; Flags: postinstall nowait skipifsilent
Filename: "{app}\warrwallpaper-studio.exe"; WorkingDir: "{app}"; Flags: nowait; Check: ShouldRelaunchStudio

[UninstallRun]
Filename: "{app}\warrwallpaper-daemon.exe"; Parameters: "--exit"; RunOnceId: "StopWarrWallpaperDaemon"; Flags: runhidden waituntilterminated
Filename: "{app}\warrwallpaper-daemon.exe"; Parameters: "--disable-startup"; RunOnceId: "RemoveWarrWallpaperStartup"; Flags: runhidden waituntilterminated

[Code]
function ShouldRelaunchStudio(): Boolean;
begin
  Result := ExpandConstant('{param:RELAUNCHSTUDIO|0}') = '1';
end;

const
  WM_CLOSE = $0010;

procedure StopWarrWallpaperProcesses();
var
  DaemonPath: string;
  StudioHwnd: HWND;
  ResultCode: Integer;
  Attempts: Integer;
begin
  DaemonPath := ExpandConstant('{app}\warrwallpaper-daemon.exe');
  if CheckForMutexes('Local\WarrWallpaperDaemon') and FileExists(DaemonPath) then
    Exec(DaemonPath, '--exit', '', SW_HIDE, ewWaitUntilTerminated, ResultCode);

  StudioHwnd := FindWindowByWindowName('WarrWallpaper');
  if StudioHwnd <> 0 then
    PostMessage(StudioHwnd, WM_CLOSE, 0, 0);

  Attempts := 0;
  while (Attempts < 10) and (CheckForMutexes('Local\WarrWallpaperDaemon,Local\WarrWallpaperStudio') or (FindWindowByWindowName('WarrWallpaper') <> 0)) do
  begin
    Sleep(500);
    Inc(Attempts);
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
begin
  StopWarrWallpaperProcesses();
  Result := '';
end;

procedure CurStepChanged(CurStep: TSetupStep);
begin
  if CurStep = ssInstall then
    StopWarrWallpaperProcesses();
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  if CurUninstallStep = usUninstall then
    StopWarrWallpaperProcesses();
end;
