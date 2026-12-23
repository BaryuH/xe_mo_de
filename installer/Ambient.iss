[Setup]
AppId=AmbientArt
AppName=Ambient Themes
AppVersion={#AppVersion}
AppPublisher=BaryuH
DefaultDirName={localappdata}\Programs\Ambient
DisableDirPage=yes
DisableProgramGroupPage=yes
UsePreviousAppDir=no
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
MinVersion=10.0.19041
WizardStyle=modern
SetupIconFile=ambient.ico
UninstallDisplayIcon={app}\ambient.ico
OutputDir=..\dist
OutputBaseFilename=Ambient-Setup-{#AppVersion}-x64
Compression=lzma2
SolidCompression=yes
ChangesEnvironment=yes
CloseApplications=no
InfoBeforeFile=welcome.txt

[Tasks]
Name: path; Description: "Add ambient and ambient-menu to my user PATH"; GroupDescription: "Terminal commands:"

[Files]
Source: "..\target\release\ambient.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\ambient-settings.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\release\ambient-wallpaper.exe"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\scripts\ambient.hlsl"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\scripts\reef.hlsl"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\scripts\reef.png"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\scripts\menu.ps1"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\scripts\ambient-menu.cmd"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\scripts\menu.json"; DestDir: "{localappdata}\Microsoft\Windows Terminal\Fragments\BaryuH.Ambient"; Flags: ignoreversion
Source: "..\README.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\THEMES.md"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\preview.png"; DestDir: "{app}"; Flags: ignoreversion
Source: "..\target\ThirdParty.txt"; DestDir: "{app}"; Flags: ignoreversion
Source: "ambient.ico"; DestDir: "{app}"; Flags: ignoreversion

[Icons]
Name: "{userprograms}\Ambient Themes\Ambient Themes"; Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File ""{app}\menu.ps1"""; IconFilename: "{app}\ambient.ico"; WorkingDir: "{app}"
Name: "{userprograms}\Ambient Themes\Getting started"; Filename: "{sys}\notepad.exe"; Parameters: """{app}\README.md"""
Name: "{userprograms}\Ambient Themes\Theme design guide"; Filename: "{sys}\notepad.exe"; Parameters: """{app}\THEMES.md"""

[Run]
Filename: "{sys}\WindowsPowerShell\v1.0\powershell.exe"; Parameters: "-NoLogo -NoProfile -ExecutionPolicy RemoteSigned -File ""{app}\menu.ps1"""; Description: "Open the theme menu"; Flags: postinstall skipifsilent nowait

[UninstallDelete]
Type: files; Name: "{app}\ambient.lock"

[Code]
const
  OwnerKey = 'Software\BaryuH\Ambient';

procedure UpdatePath(Add: Boolean);
var
  Prev, Folder, Next: String;
  AtIndex: Integer;
begin
  Folder := ExpandConstant('{app}');
  if not RegQueryStringValue(HKCU, 'Environment', 'Path', Prev) then begin
    if RegValueExists(HKCU, 'Environment', 'Path') then RaiseException('Cannot read user PATH.');
    Prev := '';
  end;
  AtIndex := Pos(';' + Lowercase(Folder) + ';', ';' + Lowercase(Prev) + ';');
  if Add then begin
    if AtIndex > 0 then exit;
    Next := Prev;
    if (Next <> '') and (Copy(Next,Length(Next),1) <> ';') then Next := Next + ';';
    if not RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Next + Folder) then RaiseException('Could not add Ambient to the user PATH.');
    RegWriteStringValue(HKCU, OwnerKey, 'PathEntry', Folder);
  end else if RegQueryStringValue(HKCU, OwnerKey, 'PathEntry', Next) and (Next = Folder) then begin
    if AtIndex > 0 then begin
      Next := Prev;
      if AtIndex = 1 then Delete(Next, 1, Length(Folder)+1)
      else Delete(Next, AtIndex-1, Length(Folder)+1);
      if not RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Next) then RaiseException('Could not remove Ambient from the user PATH.');
    end;
    RegDeleteValue(HKCU, OwnerKey, 'PathEntry');
    RegDeleteKeyIfEmpty(HKCU, OwnerKey);
  end;
end;

procedure CurStepChanged(Step: TSetupStep);
begin
  if Step = ssPostInstall then UpdatePath(WizardIsTaskSelected('path'));
end;

procedure CurUninstallStepChanged(Step: TUninstallStep);
var
  Code: Integer;
begin
  if Step = usUninstall then begin
    if not Exec(ExpandConstant('{app}\ambient-settings.exe'), 'uninstall', ExpandConstant('{app}'), SW_HIDE, ewWaitUntilTerminated, Code) or (Code <> 0) then
      RaiseException('Could not restore Terminal settings. Close the theme menu, check settings.json, then try again. Your restore.json has been kept.');
    UpdatePath(False);
  end;
end;
