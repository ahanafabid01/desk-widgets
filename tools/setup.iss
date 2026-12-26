; The installer. build.cmd compiles it with Inno Setup and passes the version.
#ifndef VERSION
  #error Run build.cmd, which passes the version.
#endif

[Setup]
AppId=DeskWidgets
AppName=Desk Widgets
AppVersion={#VERSION}
AppVerName=Desk Widgets {#VERSION}
AppPublisher=Desk Widgets
VersionInfoVersion={#VERSION}
SourceDir=..
OutputDir=.
OutputBaseFilename=DeskWidgetsSetup
SetupIconFile=tools\app.ico
UninstallDisplayIcon={app}\DeskWidgets.exe
SetupArchitecture=x64
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
; For all users in Program Files. "/CURRENTUSER" installs without administrator rights, but then cannot switch Windows Widgets off.
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=commandline
DefaultDirName={autopf}\Desk Widgets
DisableProgramGroupPage=yes
DisableWelcomePage=no
; An update keeps what is there and offers the extras unticked.
UsePreviousTasks=no
UsedUserAreasWarning=no
SetupMutex=DeskWidgetsSetup
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern dynamic windows11
WizardImageFile=tools\setup-light.png
WizardImageFileDynamicDark=tools\setup-dark.png
WizardSmallImageFile=tools\setup-icon.png
WizardSmallImageFileDynamicDark=tools\setup-icon.png

[Messages]
WelcomeLabel2=This will install [name/ver] on your computer.%n%nDesk Widgets puts a clock with 360 designs on your desktop, and has a panel with a calendar, weather, your PC, a to-do list and notes. It can take the place of Windows Widgets.%n%nIt also takes the place of Desk Clock and keeps your clock's settings.
FinishedLabel=Desk Widgets is installed. Open it with its icon next to the clock, or from the Start menu.%n%nTo remove it, go to Settings > Apps > Installed apps.

[Tasks]
Name: replace; Description: "Open Desk Widgets with Win+W instead of Windows Widgets"; GroupDescription: "Windows Widgets:"; Flags: unchecked; Check: IsAdminInstallMode
Name: start; Description: "Start with Windows"; GroupDescription: "Other:"; Flags: unchecked
Name: desktop; Description: "Create a desktop shortcut"; GroupDescription: "Other:"; Flags: unchecked

[Files]
Source: "DeskWidgets.exe"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Desk Widgets"; Filename: "{app}\DeskWidgets.exe"; Comment: "Desktop clock, calendar, weather, to-do list and notes"
Name: "{autodesktop}\Desk Widgets"; Filename: "{app}\DeskWidgets.exe"; Tasks: desktop

[Registry]
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: string; ValueName: "DeskWidgets"; ValueData: """{app}\DeskWidgets.exe"" --tray"; Tasks: start
Root: HKCU; Subkey: "Software\Microsoft\Windows\CurrentVersion\Run"; ValueType: none; ValueName: "DeskWidgets"; Flags: dontcreatekey uninsdeletevalue
Root: HKCU; Subkey: "Software\DeskWidgets"; Flags: dontcreatekey uninsdeletekey

[Run]
Filename: "{app}\DeskWidgets.exe"; Parameters: "--replace --quiet"; StatusMsg: "Switching Windows Widgets off..."; Tasks: replace
Filename: "{app}\DeskWidgets.exe"; Description: "Open Desk Widgets now"; Flags: postinstall nowait skipifsilent

[UninstallRun]
Filename: "{app}\DeskWidgets.exe"; Parameters: "--restore --quiet"; RunOnceId: "restore"; Check: IsAdminInstallMode

[Code]
{ The to-do list and the notes stay in %APPDATA%\Desk Widgets: they belong to the user, not to the program. }
procedure CurUninstallStepChanged(Step: TUninstallStep);
var I: Integer; W: HWND;
begin
  if Step <> usAppMutexCheck then Exit;
  for I := 1 to 25 do begin
    W := FindWindowByClassName('DeskWidgets');
    if W = 0 then Exit;
    PostMessage(W, $111, 99, 0);
    Sleep(200);
  end;
  SuppressibleMsgBox('Desk Widgets is still running. Choose Exit on its icon next to the clock, then uninstall again.', mbError, MB_OK, IDOK);
  Abort;
end;
