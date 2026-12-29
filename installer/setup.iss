; Made by build.ps1 with Inno Setup, https://jrsoftware.org/isinfo.php
; Excalidraw RS, which this app was made from, can be installed as well: nothing here may have a name of that one.
#ifndef Version
  #error Run build.ps1, which knows the version
#endif

[Setup]
AppId={{B3A0D6C7-52E1-4E0F-8C1D-9A7E54F2D860}
AppName=Excalipanel
AppVersion={#Version}
AppVerName=Excalipanel {#Version}
AppPublisher=Nikhil024
AppPublisherURL=https://github.com/Nikhil024/excalipanel
AppComments=Made from Excalidraw RS by Venom-a, which is a native version of Excalidraw
VersionInfoVersion={#Version}
DefaultDirName={autopf}\Excalipanel
DisableProgramGroupPage=yes
; for the user alone, without an administrator, unless they choose otherwise
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
ChangesAssociations=yes
SetupIconFile=..\assets\icon.ico
UninstallDisplayIcon={app}\excalipanel.exe
WizardStyle=modern
Compression=lzma2/max
SolidCompression=yes
SourceDir=.
OutputDir=..\target\dist
OutputBaseFilename=excalipanel-{#Version}-setup

[Languages]
Name: "en"; MessagesFile: "compiler:Default.isl"
Name: "ar"; MessagesFile: "compiler:Languages\Arabic.isl"
Name: "de"; MessagesFile: "compiler:Languages\German.isl"
Name: "es"; MessagesFile: "compiler:Languages\Spanish.isl"
Name: "fr"; MessagesFile: "compiler:Languages\French.isl"
Name: "it"; MessagesFile: "compiler:Languages\Italian.isl"
Name: "ja"; MessagesFile: "compiler:Languages\Japanese.isl"
Name: "pl"; MessagesFile: "compiler:Languages\Polish.isl"
Name: "pt"; MessagesFile: "compiler:Languages\Portuguese.isl"
Name: "ru"; MessagesFile: "compiler:Languages\Russian.isl"
Name: "tr"; MessagesFile: "compiler:Languages\Turkish.isl"

[Tasks]
Name: "desktop"; Description: "{cm:CreateDesktopIcon}"; Flags: unchecked
; not by itself if another app opens them already, such as Excalidraw RS
Name: "files"; Description: "{cm:AssocFileExtension,Excalipanel,.excalidraw}"; Check: not OtherApp
Name: "filesother"; Description: "{cm:AssocFileExtension,Excalipanel,.excalidraw}"; Flags: unchecked; Check: OtherApp

[Files]
Source: "..\target\dist\release\excalipanel.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\LICENSE"; DestDir: "{app}"; DestName: "LICENSE.txt"; Flags: ignoreversion
Source: "..\licenses\*"; DestDir: "{app}\licenses"; Flags: ignoreversion

[Icons]
Name: "{autoprograms}\Excalipanel"; Filename: "{app}\excalipanel.exe"
Name: "{autodesktop}\Excalipanel"; Filename: "{app}\excalipanel.exe"; Tasks: desktop

[Registry]
; architecture projects are only this app's, so there's nothing to ask
Root: HKA; Subkey: "Software\Classes\Excalipanel.Project"; ValueType: string; ValueData: "Excalipanel architecture project"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Excalipanel.Project\DefaultIcon"; ValueType: string; ValueData: "{app}\excalipanel.exe,0"
Root: HKA; Subkey: "Software\Classes\Excalipanel.Project\shell\open\command"; ValueType: string; ValueData: """{app}\excalipanel.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.excalipanel\OpenWithProgids"; ValueType: string; ValueName: "Excalipanel.Project"; ValueData: ""; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\.excalipanel"; ValueType: string; ValueData: "Excalipanel.Project"; Flags: uninsdeletevalue uninsdeletekeyifempty
Root: HKA; Subkey: "Software\Classes\excalipanel"; ValueType: string; ValueData: "URL:Excalipanel"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\excalipanel"; ValueType: string; ValueName: "URL Protocol"; ValueData: ""
Root: HKA; Subkey: "Software\Classes\excalipanel\shell\open\command"; ValueType: string; ValueData: """{app}\excalipanel.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\Excalipanel.Drawing"; ValueType: string; ValueData: "Excalidraw"; Flags: uninsdeletekey
Root: HKA; Subkey: "Software\Classes\Excalipanel.Drawing\DefaultIcon"; ValueType: string; ValueData: "{app}\excalipanel.exe,0"
Root: HKA; Subkey: "Software\Classes\Excalipanel.Drawing\shell\open\command"; ValueType: string; ValueData: """{app}\excalipanel.exe"" ""%1"""
Root: HKA; Subkey: "Software\Classes\.excalidraw\OpenWithProgids"; ValueType: string; ValueName: "Excalipanel.Drawing"; ValueData: ""; Flags: uninsdeletevalue
Root: HKA; Subkey: "Software\Classes\.excalidraw"; ValueType: string; ValueData: "Excalipanel.Drawing"; Tasks: files or filesother

[Run]
Filename: "{app}\excalipanel.exe"; Description: "{cm:LaunchProgram,Excalipanel}"; Flags: nowait postinstall skipifsilent
; the app updates itself, and is there again afterwards
Filename: "{app}\excalipanel.exe"; Flags: nowait runasoriginaluser; Check: Updating

[UninstallDelete]
Type: files; Name: "{app}\excalipanel.exe.old*"

[Code]
const
  Ours = 'Excalipanel.Drawing';
  Extension = 'Software\Classes\.excalidraw';
  Details = 'Software\Classes\Excalipanel.Drawing';

{ what opened drawings before this app }
function Before: String;
begin
  if not RegQueryStringValue(HKA, Extension, '', Result) then
    Result := '';
end;

function OtherApp: Boolean;
var
  Now: String;
begin
  Result := RegQueryStringValue(HKCR, '.excalidraw', '', Now) and (Now <> '') and (Now <> Ours);
end;

{ started by the app itself }
function Updating: Boolean;
begin
  Result := ExpandConstant('{param:UPDATE|0}') = '1';
end;

function InUse(Name: String): Boolean;
var
  F: TFileStream;
begin
  Result := False;
  if FileExists(Name) then
    try
      F := TFileStream.Create(Name, fmOpenReadWrite or fmShareExclusive);
      F.Free;
    except
      Result := True;
    end;
end;

{ Whether its window is open, rather than that an AI app has it running without one. }
function IsOpen(App: String): Boolean;
var
  Windows, All, One: Variant;
  Place, Command: String;
  I: Integer;
begin
  Result := False;
  try
    Windows := CreateOleObject('WbemScripting.SWbemLocator');
    Windows := Windows.ConnectServer('.', 'root\cimv2');
    All := Windows.ExecQuery(
      'SELECT ExecutablePath, CommandLine FROM Win32_Process WHERE Name = ''excalipanel.exe''');
    for I := 0 to All.Count - 1 do
    begin
      One := All.ItemIndex(I);
      if not VarIsNull(One.ExecutablePath) and not VarIsNull(One.CommandLine) then
      begin
        Place := One.ExecutablePath;
        Command := One.CommandLine;
        if (CompareText(Place, App) = 0) and (Pos('--mcp', Command) = 0) then
          Result := True;
      end;
    end;
  except
    Log('The running programs are unknown: ' + GetExceptionMessage);
  end;
end;

var
  { the program, and where it's put while it's being replaced }
  App, Aside: String;

{ Setup looks for files in use after this. AI apps may have the program running for long,
  without a window: they keep the old one, which can't be replaced but renamed. }
function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  I: Integer;
begin
  Result := '';
  App := ExpandConstant('{app}\excalipanel.exe');
  { an update is started by the window that's closing }
  if not Updating then
    while IsOpen(App) do
      if SuppressibleMsgBox(FmtMessage(SetupMessage(msgSetupAppRunningError), ['Excalipanel']), mbError, MB_OKCANCEL, IDCANCEL) <> IDOK then
      begin
        Result := SetupMessage(msgSetupAborted);
        Exit;
      end;
  DelTree(App + '.old*', False, True, False);
  for I := 1 to 50 do
    if (Updating or (I <= 10)) and InUse(App) then
      Sleep(100);
  I := 1;
  while FileExists(App + '.old' + IntToStr(I)) do
    I := I + 1;
  if InUse(App) and RenameFile(App, App + '.old' + IntToStr(I)) then
    Aside := App + '.old' + IntToStr(I);
end;

{ puts it back if there's no new one after all }
procedure DeinitializeSetup;
begin
  if (Aside <> '') and not FileExists(App) then
    RenameFile(Aside, App);
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if (Step = ssInstall) and (Before <> Ours) then
    RegWriteStringValue(HKA, Details, 'Before', Before);
end;

{ puts it back, unless another app has taken over since }
procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Old: String;
begin
  if (Step = usUninstall) and (Before = Ours) then
  begin
    if RegQueryStringValue(HKA, Details, 'Before', Old) and (Old <> '') then
      RegWriteStringValue(HKA, Extension, '', Old)
    else
      RegDeleteValue(HKA, Extension, '');
  end;
end;
