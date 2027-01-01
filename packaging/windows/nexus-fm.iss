; Build with scripts/build-windows-installer.ps1. AppId must never change on upgrade.
#if VER < EncodeVer(7, 0, 0)
  #error Inno Setup 7 or newer is required
#endif
#ifndef AppVersion
  #error AppVersion must be supplied by the build script
#endif
#ifndef PayloadDir
  #error PayloadDir must be supplied by the build script
#endif
#ifndef OutputDir
  #error OutputDir must be supplied by the build script
#endif

[Setup]
AppId={{8E73292D-4EB4-4708-AE86-498B8AD53891}
AppName=Nexus FM
AppVersion={#AppVersion}
AppPublisher=Nexus FM contributors
AppPublisherURL=https://github.com/BorekM/nexus_fm
AppSupportURL=https://github.com/BorekM/nexus_fm/issues
DefaultDirName={localappdata}\Programs\Nexus FM
DefaultGroupName=Nexus FM
DisableDirPage=no
DisableProgramGroupPage=yes
UsePreviousAppDir=yes
UsePreviousTasks=yes
PrivilegesRequired=lowest
SetupArchitecture=x64
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
OutputDir={#OutputDir}
OutputBaseFilename=NexusFM-{#AppVersion}-windows-x64-setup
SetupIconFile={#PayloadDir}\assets\nexus-fm.ico
UninstallDisplayIcon={app}\NFM.exe
UninstallDisplayName=Nexus FM
VersionInfoVersion={#AppVersion}.0
VersionInfoProductName=Nexus FM
LicenseFile={#PayloadDir}\LICENSE
WizardStyle=modern dynamic
Compression=lzma2
SolidCompression=yes
ChangesEnvironment=yes
ChangesAssociations=yes
AppMutex=Local\NexusFM.Running
SetupMutex=Local\NexusFM.Setup
CloseApplications=no
RestartApplications=no
Uninstallable=yes
#ifdef SignedBuild
SignTool=nexusfm
SignedUninstaller=yes
SignedUninstallerDir={#SignCacheDir}
#endif

[Languages]
Name: "czech"; MessagesFile: "compiler:Languages\Czech.isl"
Name: "english"; MessagesFile: "compiler:Default.isl"

[CustomMessages]
czech.DesktopTask=Vytvořit zástupce na ploše
czech.PathTask=Přidat Nexus FM do uživatelské proměnné PATH
czech.ContextTask=Přidat „Otevřít v Nexus FM“ do nabídky složek v Průzkumníku
czech.OpenHere=Otevřít v Nexus FM
czech.LaunchTask=Spustit Nexus FM
czech.InvalidPath=Pro přidání do PATH vyber adresář bez středníku.
czech.MoveInstall=Pro změnu instalačního adresáře nejprve odinstaluj původní verzi. Uživatelská nastavení zůstanou zachována.
czech.Downgrade=Je nainstalována novější verze Nexus FM. Starší verzi nelze nainstalovat přes ni.
czech.PathFailure=Nelze upravit uživatelskou proměnnou PATH.
english.DesktopTask=Create a desktop shortcut
english.PathTask=Add Nexus FM to the user PATH
english.ContextTask=Add "Open in Nexus FM" to Explorer folder menus
english.OpenHere=Open in Nexus FM
english.LaunchTask=Launch Nexus FM
english.InvalidPath=To add Nexus FM to PATH, choose a directory without a semicolon.
english.MoveInstall=To change the installation directory, uninstall the previous version first. User settings will be preserved.
english.Downgrade=A newer Nexus FM version is installed. It cannot be replaced with this older version.
english.PathFailure=The user PATH could not be updated.

[Tasks]
Name: "desktopicon"; Description: "{cm:DesktopTask}"; Flags: unchecked
Name: "addpath"; Description: "{cm:PathTask}"; Flags: unchecked
Name: "contextmenu"; Description: "{cm:ContextTask}"

[Files]
Source: "{#PayloadDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs

[Icons]
Name: "{group}\Nexus FM"; Filename: "{app}\NFM.exe"; Parameters: "--gui"; WorkingDir: "{%USERPROFILE}"
Name: "{userdesktop}\Nexus FM"; Filename: "{app}\NFM.exe"; Parameters: "--gui"; WorkingDir: "{%USERPROFILE}"; Tasks: desktopicon

[Registry]
Root: HKCU; Subkey: "Software\Nexus FM\Installer"; ValueType: string; ValueName: "InstallDir"; ValueData: "{app}"; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Nexus FM\Installer"; ValueType: string; ValueName: "Version"; ValueData: "{#AppVersion}"
Root: HKCU; Subkey: "Software\Classes\Directory\shell\NexusFM.Open"; ValueType: string; ValueData: "{cm:OpenHere}"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Directory\shell\NexusFM.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\NFM.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\shell\NexusFM.Open"; ValueType: string; ValueName: "MultiSelectModel"; ValueData: "Single"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\shell\NexusFM.Open\command"; ValueType: string; ValueData: """{app}\NFM.exe"" --gui -- ""%1\."""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\NexusFM.Open"; ValueType: string; ValueData: "{cm:OpenHere}"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\NexusFM.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\NFM.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Directory\Background\shell\NexusFM.Open\command"; ValueType: string; ValueData: """{app}\NFM.exe"" --gui -- ""%V\."""; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Drive\shell\NexusFM.Open"; ValueType: string; ValueData: "{cm:OpenHere}"; Tasks: contextmenu; Flags: uninsdeletekey
Root: HKCU; Subkey: "Software\Classes\Drive\shell\NexusFM.Open"; ValueType: string; ValueName: "Icon"; ValueData: """{app}\NFM.exe"",0"; Tasks: contextmenu
Root: HKCU; Subkey: "Software\Classes\Drive\shell\NexusFM.Open\command"; ValueType: string; ValueData: """{app}\NFM.exe"" --gui -- ""%1\."""; Tasks: contextmenu

[Run]
Filename: "{app}\NFM.exe"; Parameters: "--gui"; WorkingDir: "{%USERPROFILE}"; Description: "{cm:LaunchTask}"; Flags: nowait postinstall skipifsilent

[Code]
const
  StateKey = 'Software\Nexus FM\Installer';

function ExpandEnvironmentStringsW(Source, Buffer: String; Size: Cardinal): Cardinal;
  external 'ExpandEnvironmentStringsW@kernel32.dll stdcall';
function CompareStringOrdinal(Left: String; LeftLength: Integer; Right: String;
  RightLength, IgnoreCase: Integer): Integer;
  external 'CompareStringOrdinal@kernel32.dll stdcall';

function NormalPath(Value: String): String;
var
  Buffer: String;
  Count: Cardinal;
begin
  Value := Trim(Value);
  if (Length(Value) >= 2) and (Value[1] = '"') and (Value[Length(Value)] = '"') then
    Value := Copy(Value, 2, Length(Value) - 2);
  Buffer := StringOfChar(#0, 32768);
  Count := ExpandEnvironmentStringsW(Value, Buffer, 32768);
  if (Count > 0) and (Count <= 32768) then begin
    SetLength(Buffer, Count - 1);
    Value := Buffer;
  end;
  StringChangeEx(Value, '/', '\', True);
  while (Length(Value) > 3) and (Value[Length(Value)] = '\') do
    Delete(Value, Length(Value), 1);
  Result := Value;
end;

function SamePath(Left, Right: String): Boolean;
begin
  { Ordinal Unicode comparison also handles Czech characters in user paths. }
  Result := CompareStringOrdinal(NormalPath(Left), -1, NormalPath(Right), -1, 1) = 2;
end;

function PathParts(Value: String): TArrayOfString;
var
  Index, Count: Integer;
begin
  SetArrayLength(Result, 0);
  repeat
    Index := Pos(';', Value);
    Count := GetArrayLength(Result);
    SetArrayLength(Result, Count + 1);
    if Index = 0 then begin
      Result[Count] := Value;
      break;
    end;
    Result[Count] := Copy(Value, 1, Index - 1);
    Delete(Value, 1, Index);
  until False;
end;

function ContainsPath(Value, Entry: String): Boolean;
var
  Parts: TArrayOfString;
  Index: Integer;
begin
  Result := False;
  Parts := PathParts(Value);
  for Index := 0 to GetArrayLength(Parts) - 1 do
    if SamePath(Parts[Index], Entry) then begin
      Result := True;
      exit;
    end;
end;

procedure RemoveOwnedPath;
var
  Entry, Value, Updated: String;
  Parts: TArrayOfString;
  Index: Integer;
  Removed, First: Boolean;
  Created: Cardinal;
begin
  if not RegQueryStringValue(HKCU, StateKey, 'PathEntry', Entry) then exit;
  if RegQueryStringValue(HKCU, 'Environment', 'Path', Value) then begin
    Parts := PathParts(Value);
    Updated := '';
    Removed := False;
    First := True;
    for Index := 0 to GetArrayLength(Parts) - 1 do begin
      if (not Removed) and SamePath(Parts[Index], Entry) then
        Removed := True
      else begin
        if not First then Updated := Updated + ';';
        Updated := Updated + Parts[Index];
        First := False;
      end;
    end;
    Created := 0;
    RegQueryDWordValue(HKCU, StateKey, 'PathValueCreated', Created);
    if (Updated = '') and (Created = 1) then begin
      if not RegDeleteValue(HKCU, 'Environment', 'Path') then
        RaiseException(CustomMessage('PathFailure'));
    end else if not RegWriteStringValue(HKCU, 'Environment', 'Path', Updated) then
      RaiseException(CustomMessage('PathFailure'));
  end;
  RegDeleteValue(HKCU, StateKey, 'PathEntry');
  RegDeleteValue(HKCU, StateKey, 'PathValueCreated');
end;

procedure ApplyPathTask;
var
  Value, Entry: String;
  Existed: Boolean;
begin
  if not WizardIsTaskSelected('addpath') then begin
    RemoveOwnedPath;
    exit;
  end;
  Entry := ExpandConstant('{app}');
  Existed := RegQueryStringValue(HKCU, 'Environment', 'Path', Value);
  if (not Existed) and RegValueExists(HKCU, 'Environment', 'Path') then
    RaiseException(CustomMessage('PathFailure'));
  if ContainsPath(Value, Entry) then exit;
  if Length(Value) + Length(Entry) + 1 >= 32767 then
    RaiseException(CustomMessage('PathFailure'));
  if Value <> '' then Value := Value + ';';
  Value := Value + Entry;
  if not RegWriteStringValue(HKCU, StateKey, 'PathEntry', Entry) then
    RaiseException(CustomMessage('PathFailure'));
  if Existed then begin
    if not RegWriteDWordValue(HKCU, StateKey, 'PathValueCreated', 0) then
      RaiseException(CustomMessage('PathFailure'));
    if not RegWriteStringValue(HKCU, 'Environment', 'Path', Value) then
      RaiseException(CustomMessage('PathFailure'));
  end else begin
    if not RegWriteDWordValue(HKCU, StateKey, 'PathValueCreated', 1) then
      RaiseException(CustomMessage('PathFailure'));
    if not RegWriteExpandStringValue(HKCU, 'Environment', 'Path', Value) then
      RaiseException(CustomMessage('PathFailure'));
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  PreviousDir, PreviousVersion: String;
  OldVersion, NewVersion: Int64;
begin
  Result := '';
  if WizardIsTaskSelected('addpath') and (Pos(';', ExpandConstant('{app}')) > 0) then
    Result := CustomMessage('InvalidPath')
  else if RegQueryStringValue(HKCU, StateKey, 'InstallDir', PreviousDir) and
    (not SamePath(PreviousDir, ExpandConstant('{app}'))) then
    Result := CustomMessage('MoveInstall')
  else if RegQueryStringValue(HKCU, StateKey, 'Version', PreviousVersion) then
    if StrToVersion(PreviousVersion, OldVersion) and StrToVersion('{#AppVersion}', NewVersion) then
      if OldVersion > NewVersion then Result := CustomMessage('Downgrade');
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  Owned: Cardinal;
begin
  if CurStep = ssPostInstall then begin
    if WizardIsTaskSelected('desktopicon') then
      RegWriteDWordValue(HKCU, StateKey, 'DesktopOwned', 1)
    else if RegQueryDWordValue(HKCU, StateKey, 'DesktopOwned', Owned) then begin
      if Owned = 1 then DeleteFile(ExpandConstant('{userdesktop}\Nexus FM.lnk'));
      RegDeleteValue(HKCU, StateKey, 'DesktopOwned');
    end;
    if WizardIsTaskSelected('contextmenu') then
      RegWriteDWordValue(HKCU, StateKey, 'ContextOwned', 1)
    else if RegQueryDWordValue(HKCU, StateKey, 'ContextOwned', Owned) then begin
      if Owned = 1 then begin
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\Directory\shell\NexusFM.Open');
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\Directory\Background\shell\NexusFM.Open');
        RegDeleteKeyIncludingSubkeys(HKCU, 'Software\Classes\Drive\shell\NexusFM.Open');
      end;
      RegDeleteValue(HKCU, StateKey, 'ContextOwned');
    end;
    ApplyPathTask;
  end;
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
begin
  { Read our ownership marker before Inno removes the installer's registry key. }
  if CurUninstallStep = usUninstall then RemoveOwnedPath;
end;
