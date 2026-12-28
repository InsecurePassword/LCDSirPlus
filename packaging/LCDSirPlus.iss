#ifndef PayloadRoot
  #error PayloadRoot must identify the explicitly staged installer payload
#endif
#ifndef SourceIdentity
  #error SourceIdentity must identify the explicitly staged source
#endif

#define SourceIdentityHex Copy(SourceIdentity, 1, 9) == "WORKTREE-" ? Copy(SourceIdentity, 10) : SourceIdentity
#if !((Len(SourceIdentity) == 40) || ((Len(SourceIdentity) == 73) && (Copy(SourceIdentity, 1, 9) == "WORKTREE-")))
  #error SourceIdentity must be 40 lowercase hex or WORKTREE- followed by 64 lowercase hex
#endif
#define SourceIdentityIndex
#sub ValidateSourceIdentityCharacter
  #if Pos(Copy(SourceIdentityHex, SourceIdentityIndex, 1), "0123456789abcdef") == 0
    #error SourceIdentity contains a non-lowercase-hex character
  #endif
#endsub
#for {SourceIdentityIndex = 1; SourceIdentityIndex <= Len(SourceIdentityHex); SourceIdentityIndex++} ValidateSourceIdentityCharacter

#define SourceMarkerPath AddBackslash(PayloadRoot) + "SOURCE-COMMIT.txt"
#define SourceMarkerHandle FileOpen(SourceMarkerPath)
#if !SourceMarkerHandle
  #error SOURCE-COMMIT.txt must be an explicitly staged installer input
#endif
#define SourceMarkerIdentity FileRead(SourceMarkerHandle)
#if !FileEof(SourceMarkerHandle)
  #error SOURCE-COMMIT.txt must contain exactly one line
#endif
#expr FileClose(SourceMarkerHandle)
#if SourceMarkerIdentity != SourceIdentity
  #error SOURCE-COMMIT.txt does not match SourceIdentity
#endif

#define AppName "LCDSirPlus"
#define AppVersion "0.4.31"
#define AppId "{EEC8142F-9507-4D89-AF3F-D6BDD0804E5E}"
#define StartupTaskName "LCDSirPlus"
#define LegacyStartupTaskPrefix "LCDSirPlus_EEC8142F-9507-4D89-AF3F-D6BDD0804E5E_Startup_"
#define TaskIdentity "LCDSirPlus {EEC8142F-9507-4D89-AF3F-D6BDD0804E5E}"
#define TaskDescription "LCDSirPlus interactive startup task"
#define UninstallKey "Software\Microsoft\Windows\CurrentVersion\Uninstall\{EEC8142F-9507-4D89-AF3F-D6BDD0804E5E}_is1"
#define OwnerMetadataName "LCDSirPlus-Owner.txt"
#define OwnerMetadataHeader "LCDSirPlus installer owner v1"
#define OwnerRecoveryKey "Software\LCDSirPlus\Installer\EEC8142F-9507-4D89-AF3F-D6BDD0804E5E"
#define PawnIOSetup "PawnIO_setup.exe"
#define PawnIOHash "1f519a22e47187f70a1379a48ca604981c4fcf694f4e65b734aaa74a9fba3032"
#define ApprovalImageHash GetSHA256OfFile(AddBackslash(PayloadRoot) + "LCDSirPlus.exe")

[Setup]
AppId={{#AppId}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher=LCDSirPlus contributors
AppPublisherURL=https://github.com/InsecurePassword/LCDSirPlus
AppSupportURL=https://github.com/InsecurePassword/LCDSirPlus
AppUpdatesURL=https://github.com/InsecurePassword/LCDSirPlus/releases
AppModifyPath={code:GetModifyPath}
VersionInfoVersion={#AppVersion}.0
VersionInfoCompany=LCDSirPlus contributors
VersionInfoDescription=LCDSirPlus Setup
VersionInfoProductName=LCDSirPlus
VersionInfoProductVersion={#AppVersion}
DefaultDirName={code:GetDefaultDirName}
DefaultGroupName=LCDSirPlus
DisableProgramGroupPage=auto
AllowNoIcons=yes
PrivilegesRequired=admin
PrivilegesRequiredOverridesAllowed=commandline
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0.22000
UninstallDisplayIcon={app}\LCDSirPlus.exe
AppMutex=Local\LCDSirPlus.Runtime
CloseApplications=yes
RestartApplications=yes
RestartIfNeededByRun=no
Compression=lzma2/max
CompressionThreads=1
LZMANumBlockThreads=1
SolidCompression=yes
Encryption=no
OutputDir=.
OutputBaseFilename=LCDSirPlus-{#AppVersion}-win-x64-setup
SetupLogging=yes
WizardStyle=modern

; ModifyPath reruns the cached exact setup with its real Inno scope switch.

[Tasks]
Name: "startmenu"; Description: "Create Start Menu shortcuts"; GroupDescription: "Shortcuts:"
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"; Flags: unchecked
Name: "startup"; Description: "Start LCDSirPlus when I sign in (administrator thermal helper)"; GroupDescription: "Startup (only the original administrator account can change it):"; Check: IsAdminInstallMode

[Files]
Source: "{#PayloadRoot}\prerequisites\{#PawnIOSetup}"; Flags: dontcopy noencryption notimestamp
Source: "{#PayloadRoot}\licenses\PawnIO\NOTICE.txt"; DestDir: "{app}\licenses\PawnIO"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\licenses\PawnIO\COPYING"; DestDir: "{app}\licenses\PawnIO"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\LCDSirPlus.exe"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\lcdsirplus_discord.dll"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\PresentMon.exe"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\BlackSharp.Core.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\DiskInfoToolkit.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\HidSharp.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\LCDSirPlus.Thermal.exe"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\LCDSirPlus.Thermal.exe.config"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\LibreHardwareMonitorLib.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\RAMSPDToolkit-NDD.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\System.Buffers.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\System.CodeDom.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\System.Memory.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\System.Numerics.Vectors.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\System.Runtime.CompilerServices.Unsafe.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\System.Security.AccessControl.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\System.Security.Principal.Windows.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\System.Threading.AccessControl.dll"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\thermal\THIRD_PARTY.txt"; DestDir: "{app}\thermal"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\lcdsirplus.default.txt"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\lcdsirplus.layout"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\SOURCE-COMMIT.txt"; DestDir: "{app}"; Attribs: readonly; Flags: overwritereadonly uninsremovereadonly ignoreversion notimestamp
Source: "{#PayloadRoot}\README.md"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\modules.md"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\RELEASE-NOTES.md"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\SECURITY.md"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\LICENSE"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\THIRD_PARTY_LICENSES.txt"; DestDir: "{app}"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\docs\CONFIGURATION.md"; DestDir: "{app}\docs"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\docs\INSTRUCTION-MANUAL.md"; DestDir: "{app}\docs"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\docs\LCDSirPlus-Instruction-Manual.pdf"; DestDir: "{app}\docs"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\licenses\PresentMon\LICENSE.txt"; DestDir: "{app}\licenses\PresentMon"; Flags: ignoreversion notimestamp
Source: "{#PayloadRoot}\licenses\PresentMon\THIRD_PARTY.txt"; DestDir: "{app}\licenses\PresentMon"; Flags: ignoreversion notimestamp

[Icons]
Name: "{autoprograms}\LCDSirPlus\LCDSirPlus"; Filename: "{app}\LCDSirPlus.exe"; WorkingDir: "{app}"; Tasks: startmenu
Name: "{autoprograms}\LCDSirPlus\Instruction Manual"; Filename: "{app}\docs\LCDSirPlus-Instruction-Manual.pdf"; Tasks: startmenu
Name: "{autoprograms}\LCDSirPlus\Security"; Filename: "{app}\SECURITY.md"; Tasks: startmenu
Name: "{autoprograms}\LCDSirPlus\Uninstall LCDSirPlus"; Filename: "{uninstallexe}"; Tasks: startmenu
Name: "{autodesktop}\LCDSirPlus"; Filename: "{app}\LCDSirPlus.exe"; WorkingDir: "{app}"; Tasks: desktopicon

[Registry]
Root: HKA64; Subkey: "{#OwnerRecoveryKey}"; ValueType: string; ValueName: "OwnerBinding"; ValueData: "{code:GetOwnerBinding}"; Flags: uninsdeletevalue uninsdeletekeyifempty; Check: ShouldWriteOwnerBinding

[UninstallDelete]
Type: files; Name: "{app}\installer\LCDSirPlus-Setup.exe"
Type: files; Name: "{app}\installer\{#OwnerMetadataName}"
Type: files; Name: "{app}\installer\{#OwnerMetadataName}.new"
Type: dirifempty; Name: "{app}\installer"

[Code]
const
  UninstallKey = '{#UninstallKey}';
  MoveFileReplaceExisting = 1;
  MoveFileWriteThrough = 8;
  HexDigits = '0123456789ABCDEF';

function MoveFileEx(ExistingFileName, NewFileName: String;
  Flags: Cardinal): Boolean;
  external 'MoveFileExW@kernel32.dll stdcall';

type
  TApprovalHandles = array of Cardinal;
  { The pinned Inno Setup 6.7.3 installer process is x86, even when installing
    in 64-bit mode. Pointers in its TOKEN_USER ABI are four bytes. }
  TTokenUserBuffer = record
    Sid: Cardinal;
    Attributes: Cardinal;
    SidStorage: array[0..184] of Byte;
  end;
  TTokenPrivilege = record
    Count, LuidLow: Cardinal;
    LuidHigh: Integer;
    Attributes: Cardinal;
  end;

function GetShellWindow: HWND;
  external 'GetShellWindow@user32.dll stdcall';
function GetWindowThreadProcessId(Window: HWND; var ProcessId: Cardinal): Cardinal;
  external 'GetWindowThreadProcessId@user32.dll stdcall';
function GetCurrentProcess: Cardinal;
  external 'GetCurrentProcess@kernel32.dll stdcall';
function OpenProcess(Access: Cardinal; Inherit: Boolean; ProcessId: Cardinal): Cardinal;
  external 'OpenProcess@kernel32.dll stdcall';
function CloseHandle(Handle: Cardinal): Boolean;
  external 'CloseHandle@kernel32.dll stdcall';
function OpenProcessToken(Process: Cardinal; Access: Cardinal; var Token: Cardinal): Boolean;
  external 'OpenProcessToken@advapi32.dll stdcall';
function LookupPrivilegeValue(SystemName: Cardinal; Name: String;
    var Low: Cardinal): Boolean;
  external 'LookupPrivilegeValueW@advapi32.dll stdcall';
function AdjustTokenPrivileges(Token: Cardinal; DisableAll: Boolean;
    var State: TTokenPrivilege; Size: Cardinal; var Previous: TTokenPrivilege;
    var Required: Cardinal): Boolean;
  external 'AdjustTokenPrivileges@advapi32.dll stdcall';
function RestoreTokenPrivileges(Token: Cardinal; DisableAll: Boolean;
    var State: TTokenPrivilege; Size, Previous, Required: Cardinal): Boolean;
  external 'AdjustTokenPrivileges@advapi32.dll stdcall';
function GetTokenInformation(Token: Cardinal; InfoClass: Cardinal;
    var Buffer: TTokenUserBuffer; BufferSize: Cardinal; var Required: Cardinal): Boolean;
  external 'GetTokenInformation@advapi32.dll stdcall';
function ConvertSidToStringSid(Sid: Cardinal; var Text: Cardinal): Boolean;
  external 'ConvertSidToStringSidW@advapi32.dll stdcall';
function SidStringLength(Text: Cardinal): Integer;
  external 'lstrlenW@kernel32.dll stdcall';
function CopySidString(Destination: String; Source: Cardinal; Capacity: Integer): Cardinal;
  external 'lstrcpynW@kernel32.dll stdcall';
function LocalFree(Memory: Cardinal): Cardinal;
  external 'LocalFree@kernel32.dll stdcall';
function OpenApprovalImage(Path: String; Access, Share, Security, Creation,
    Flags, Template: Cardinal): Cardinal;
  external 'CreateFileW@kernel32.dll stdcall';
function ApprovalImageAttributes(Path: String): Cardinal;
  external 'GetFileAttributesW@kernel32.dll stdcall';

var
  PreviousInstallDir, CurrentUserSid, CurrentTaskName, PriorCacheCopy,
    PriorOwnerCopy, UninstallTaskSid, UninstallTaskName: String;
  HadPriorCache, HadPriorOwner, SourceIsCache, PostInstallFailed,
    TaskOutcomeUncertain, PreserveMachineStartup, PawnIONeedsRestart,
    LegacyCurrentUserRepair: Boolean;

procedure AddScriptLine(var Script: String; const Line: String);
begin
  Script := Script + Line + #13#10;
end;

function CopyFileAtomic(const Source, Destination: String): Boolean;
var
  PendingPath: String;
begin
  PendingPath := Destination + '.new';
  DeleteFile(PendingPath);
  Result := CopyFile(Source, PendingPath, False);
  if Result then
    Result := MoveFileEx(PendingPath, Destination,
      MoveFileReplaceExisting or MoveFileWriteThrough);
  if not Result then
    DeleteFile(PendingPath);
end;

function QuoteWindowsArg(const Value: String): String;
var
  I, J, Backslashes: Integer;
begin
  for I := 1 to Length(Value) do
    if (Value[I] = #0) or (Value[I] = #13) or (Value[I] = #10) then
      RaiseException('NUL, CR, and LF are not allowed in helper arguments.');
  Result := '"';
  Backslashes := 0;
  for I := 1 to Length(Value) do begin
    if Value[I] = '\' then
      Backslashes := Backslashes + 1
    else begin
      if Value[I] = '"' then begin
        for J := 1 to (Backslashes * 2) + 1 do
          Result := Result + '\';
        Result := Result + '"';
      end
      else begin
        for J := 1 to Backslashes do
          Result := Result + '\';
        Result := Result + Value[I];
      end;
      Backslashes := 0;
    end;
  end;
  for J := 1 to Backslashes * 2 do
    Result := Result + '\';
  Result := Result + '"';
end;

function PowerShellHex(const Value: String): String;
var
  I, WordValue: Integer;
begin
  Result := '';
  for I := 1 to Length(Value) do begin
    WordValue := Ord(Value[I]);
    Result := Result + Copy(HexDigits, (WordValue shr 12) + 1, 1) +
      Copy(HexDigits, ((WordValue shr 8) and $f) + 1, 1) +
      Copy(HexDigits, ((WordValue shr 4) and $f) + 1, 1) +
      Copy(HexDigits, (WordValue and $f) + 1, 1);
  end;
end;

function HasSetupSwitch(const Name: String): Boolean;
var
  I: Integer;
begin
  Result := True;
  for I := 1 to ParamCount do
    if CompareText(ParamStr(I), Name) = 0 then
      Exit;
  Result := False;
end;

function IsSidValue(const Value: String): Boolean;
var
  I: Integer;
begin
  Result := False;
  if Length(Value) < 7 then
    Exit;
  Result := (CompareText(Copy(Value, 1, 4), 'S-1-') = 0) and
    (Value[5] <> '-') and (Value[Length(Value)] <> '-') and
    (Pos('-', Copy(Value, 5, Length(Value))) > 0);
  if not Result then
    Exit;
  for I := 5 to Length(Value) do begin
    if not (((Value[I] >= '0') and (Value[I] <= '9')) or
        (Value[I] = '-')) or
        ((Value[I] = '-') and (Value[I - 1] = '-')) then begin
      Result := False;
      Exit;
    end;
  end;
end;

function OpenOwnerToken(Process: Cardinal; var Token: Cardinal): Boolean;
var
  SelfToken, Required: Cardinal;
  Enable, Previous: TTokenPrivilege;
begin
  Result := OpenProcessToken(Process, $0008, Token);
  if Result or not IsAdmin then
    Exit;
  if not OpenProcessToken(GetCurrentProcess, $0028, SelfToken) then
    Exit;
  try
    Enable.Count := 1;
    Enable.Attributes := 2;
    if not LookupPrivilegeValue(0, 'SeDebugPrivilege', Enable.LuidLow) then
      Exit;
    Required := 0;
    if not AdjustTokenPrivileges(SelfToken, False, Enable, SizeOf(Previous), Previous, Required) then
      Exit;
    try
      Result := OpenProcessToken(Process, $0008, Token);
    finally
      if not RestoreTokenPrivileges(SelfToken, False, Previous, 0, 0, 0) then begin
        if Result then
          CloseHandle(Token);
        Result := False;
      end;
    end;
  finally
    CloseHandle(SelfToken);
  end;
end;

function ReadTokenSid(Token, InfoClass: Cardinal; var Sid: String): Boolean;
var
  Text, Required: Cardinal;
  Count: Integer;
  User: TTokenUserBuffer;
begin
  Result := False;
  Sid := '';
  if not GetTokenInformation(Token, InfoClass, User, SizeOf(User), Required) or
      not ConvertSidToStringSid(User.Sid, Text) then
    Exit;
  try
    Count := SidStringLength(Text);
    if (Count < 7) or (Count > 184) then
      Exit;
    SetLength(Sid, Count + 1);
    if CopySidString(Sid, Text, Count + 1) = 0 then
      Exit;
    SetLength(Sid, Count);
    Result := IsSidValue(Sid);
  finally
    LocalFree(Text);
  end;
end;

function ReadSetupOwnerSid(var Sid: String): Boolean;
var
  Process, Token, Pid, AfterPid: Cardinal;
  Window: HWND;
  Integrity: String;
begin
  Result := False;
  Sid := '';
  Process := GetCurrentProcess;
  if IsAdmin then begin
    { Setup's elevated token can be a different account from the desktop. }
    Window := GetShellWindow;
    if (Window = 0) or (GetWindowThreadProcessId(Window, Pid) = 0) then
      Exit;
    Process := OpenProcess($1000, False, Pid);
    if Process = 0 then
      Exit;
  end;
  try
    if not OpenOwnerToken(Process, Token) then
      Exit;
    try
      if LegacyCurrentUserRepair and
          (not ReadTokenSid(Token, 25, Integrity) or (Integrity <> 'S-1-16-8192')) then
        Exit;
      Result := ReadTokenSid(Token, 1, Sid);
      if IsAdmin then
        Result := Result and (GetShellWindow = Window) and
          (GetWindowThreadProcessId(Window, AfterPid) <> 0) and (AfterPid = Pid);
    finally
      CloseHandle(Token);
    end;
  finally
    if IsAdmin then
      CloseHandle(Process);
  end;
end;

function ScopeRoot: Integer;
begin
  if LegacyCurrentUserRepair then
    Result := HKCU64
  else
    Result := HKLM64;
end;

function ReadRegisteredInstallDir(Root: Integer; var InstallDir: String): Boolean;
var
  DisplayName: String;
begin
  InstallDir := '';
  Result := RegQueryStringValue(Root, UninstallKey, 'DisplayName', DisplayName) and
    ((CompareText(DisplayName, '{#AppName}') = 0) or
     (CompareText(Copy(DisplayName, 1, Length('{#AppName} ')), '{#AppName} ') = 0)) and
    RegQueryStringValue(Root, UninstallKey, 'InstallLocation', InstallDir) and
    (Trim(InstallDir) <> '');
end;

function GetDefaultDirName(const Param: String): String;
var
  RegisteredDir: String;
begin
  if (IsAdminInstallMode and ReadRegisteredInstallDir(HKLM64, RegisteredDir)) or
      (not IsAdminInstallMode and ReadRegisteredInstallDir(HKCU64, RegisteredDir)) then
    Result := RegisteredDir
  else
    Result := ExpandConstant('{autopf}\LCDSirPlus');
end;

function LockApprovalDirectories(const Folder: String; var Handles: TApprovalHandles): Boolean;
var
  Directories: TArrayOfString;
  Path, Parent, Drive: String;
  I: Integer;
  Handle, Attributes: Cardinal;
begin
  Result := False;
  Path := RemoveBackslashUnlessRoot(ExpandFileName(Folder));
  Drive := ExtractFileDrive(Path);
  if (Length(Drive) <> 2) or (Copy(Drive, 2, 1) <> ':') or
      (CompareText(Drive, ExtractFileDrive(ExpandConstant('{localappdata}'))) <> 0) then
    Exit;
  while CompareText(Path, AddBackslash(Drive)) <> 0 do begin
    SetArrayLength(Directories, GetArrayLength(Directories) + 1);
    Directories[GetArrayLength(Directories) - 1] := Path;
    Parent := ExtractFileDir(Path);
    if (Parent = '') or (CompareText(Parent, Path) = 0) then
      Exit;
    Path := Parent;
  end;
  for I := GetArrayLength(Directories) - 1 downto 0 do begin
    { Attribute-only access does not participate in Windows sharing checks. }
    Handle := OpenApprovalImage(Directories[I], $81, 1, 0, 3, $02200000, 0);
    if Handle = $FFFFFFFF then
      Exit;
    SetArrayLength(Handles, GetArrayLength(Handles) + 1);
    Handles[GetArrayLength(Handles) - 1] := Handle;
    Attributes := ApprovalImageAttributes(Directories[I]);
    if (Attributes = $FFFFFFFF) or ((Attributes and $400) <> 0) or
        ((Attributes and $10) = 0) then
      Exit;
  end;
  Result := True;
end;

function ApproveCurrentUserRepair: Boolean;
var
  ApprovalImage: String;
  DirectoryHandles: TApprovalHandles;
  Handle, Attributes: Cardinal;
  ApprovalExitCode, I: Integer;
begin
  Result := False;
  ExtractTemporaryFile('LCDSirPlus.exe');
  ApprovalImage := ExpandConstant('{tmp}\LCDSirPlus.exe');
  try
    if not LockApprovalDirectories(ExtractFileDir(ApprovalImage), DirectoryHandles) then
      Exit;
    { Retain a read-only handle without write or delete sharing until the child exits. }
    Handle := OpenApprovalImage(ApprovalImage, $80000000, 1, 0, 3, $00200000, 0);
    if Handle = $FFFFFFFF then
      Exit;
    try
      Attributes := ApprovalImageAttributes(ApprovalImage);
      if (Attributes = $FFFFFFFF) or ((Attributes and $400) <> 0) or
          (CompareText(GetSHA256OfFile(ApprovalImage), '{#ApprovalImageHash}') <> 0) then
        Exit;
      Result := ShellExec('runas', ApprovalImage, '--approve-current-user-repair',
        ExpandConstant('{sys}'), SW_HIDE, ewWaitUntilTerminated, ApprovalExitCode) and
        (ApprovalExitCode = 0);
    finally
      CloseHandle(Handle);
    end;
  finally
    for I := GetArrayLength(DirectoryHandles) - 1 downto 0 do
      CloseHandle(DirectoryHandles[I]);
  end;
end;

function InitializeSetup: Boolean;
var
  LegacyDir: String;
begin
  LegacyCurrentUserRepair := not IsAdminInstallMode;
  if LegacyCurrentUserRepair then begin
    if not HasSetupSwitch('/CURRENTUSER') or HasSetupSwitch('/ALLUSERS') or IsAdmin or
        not ReadSetupOwnerSid(CurrentUserSid) or
        not ReadRegisteredInstallDir(HKCU64, LegacyDir) then begin
      SuppressibleMsgBox('Current-user setup can only repair a registered per-user copy from that account''s normal desktop.',
        mbError, MB_OK, IDOK);
      Result := False;
      Exit;
    end;
    PreviousInstallDir := LegacyDir;
    if not ApproveCurrentUserRepair then begin
      Result := False;
      Exit;
    end;
  end;
  Result := True;
end;

function ShouldSkipPage(PageID: Integer): Boolean;
begin
  Result := LegacyCurrentUserRepair and (PageID = wpSelectTasks);
end;

function GetOwnerBinding(const Param: String): String;
begin
  if not IsSidValue(CurrentUserSid) then
    RaiseException('Setup could not record the verified Windows account.');
  Result := CurrentUserSid + '|' +
    RemoveBackslashUnlessRoot(ExpandFileName(ExpandConstant('{app}')));
end;

function ShouldWriteOwnerBinding: Boolean;
begin
  Result := not PreserveMachineStartup;
end;

function ReadOwnerBinding(Root: Integer; const InstallDir: String; var OwnerSid: String): Boolean;
var
  Binding: String;
  Separator: Integer;
begin
  Result := False;
  OwnerSid := '';
  if not RegQueryStringValue(Root, '{#OwnerRecoveryKey}', 'OwnerBinding', Binding) then
    Exit;
  Separator := Pos('|', Binding);
  if Separator <= 1 then
    Exit;
  OwnerSid := Copy(Binding, 1, Separator - 1);
  Result := IsSidValue(OwnerSid) and
    (CompareText(Copy(Binding, Separator + 1, Length(Binding)),
      RemoveBackslashUnlessRoot(ExpandFileName(InstallDir))) = 0);
end;

function GetModifyPath(const Param: String): String;
begin
  Result := '"' + ExpandConstant('{app}\installer\LCDSirPlus-Setup.exe') + '"';
  if LegacyCurrentUserRepair then
    Result := Result + ' /CURRENTUSER';
end;

function OwnerMetadataPath(const InstallDir: String): String;
begin
  Result := AddBackslash(InstallDir) + 'installer\{#OwnerMetadataName}';
end;

function ReadOwnerMetadata(const InstallDir: String; var OwnerSid,
  TaskName: String): Boolean;
var
  Data: AnsiString;
  Text, Prefix, Tail: String;
  LineEnd: Integer;
begin
  Result := False;
  OwnerSid := '';
  TaskName := '';
  if not LoadStringFromFile(OwnerMetadataPath(InstallDir), Data) then
    Exit;
  Text := String(Data);
  Prefix := '{#OwnerMetadataHeader}' + #13#10;
  if Copy(Text, 1, Length(Prefix)) <> Prefix then
    Exit;
  Tail := Copy(Text, Length(Prefix) + 1, Length(Text));
  LineEnd := Pos(#13#10, Tail);
  if LineEnd <= 1 then
    Exit;
  OwnerSid := Copy(Tail, 1, LineEnd - 1);
  TaskName := Copy(Tail, LineEnd + 2, Length(Tail));
  if (Length(TaskName) < 2) or
      (Copy(TaskName, Length(TaskName) - 1, 2) <> #13#10) then
    Exit;
  Delete(TaskName, Length(TaskName) - 1, 2);
  if (Pos(#13, TaskName) <> 0) or (Pos(#10, TaskName) <> 0) or
      not IsSidValue(OwnerSid) then
    Exit;
  Result := (TaskName = '') or
    (CompareText(TaskName, '{#StartupTaskName}') = 0) or
    (CompareText(TaskName, '{#LegacyStartupTaskPrefix}' + OwnerSid) = 0);
end;

function WriteOwnerMetadata(const OwnerSid, TaskName: String): Boolean;
var
  Content, Destination, PendingPath, VerifiedSid, VerifiedTask: String;
begin
  Content := '{#OwnerMetadataHeader}' + #13#10 + OwnerSid + #13#10 +
    TaskName + #13#10;
  Destination := OwnerMetadataPath(ExpandConstant('{app}'));
  PendingPath := Destination + '.new';
  DeleteFile(PendingPath);
  Result := SaveStringToFile(PendingPath, AnsiString(Content), False) and
    MoveFileEx(PendingPath, Destination,
      MoveFileReplaceExisting or MoveFileWriteThrough) and
    ReadOwnerMetadata(ExpandConstant('{app}'), VerifiedSid, VerifiedTask) and
    (CompareText(VerifiedSid, OwnerSid) = 0) and
    (CompareText(VerifiedTask, TaskName) = 0);
  if not Result then
    DeleteFile(PendingPath);
end;

function TrustedMachineInstallFolder(const AppDir: String): Boolean;
var
  Code, RegisteredDir: String;
  ExitCode: Integer;
begin
  Result := False;
  if CompareText(RemoveBackslashUnlessRoot(ExpandFileName(AppDir)),
      ExpandConstant('{commonpf64}\LCDSirPlus')) <> 0 then begin
    if not ReadRegisteredInstallDir(HKLM64, RegisteredDir) or
        (CompareText(RemoveBackslashUnlessRoot(ExpandFileName(AppDir)),
          RemoveBackslashUnlessRoot(ExpandFileName(RegisteredDir))) <> 0) then
      Exit;
  end;
  { The command is static and resolves the machine Program Files directory
    itself. Never run maintenance code from a folder a standard user can edit. }
  Code :=
    '$ErrorActionPreference=''Stop''; try {' +
    '$env:PSModulePath=[IO.Path]::Combine($PSHOME,''Modules'');' +
    '$pf=[Environment]::GetFolderPath(''ProgramFiles'');' +
    '$drive=[IO.Path]::GetPathRoot($pf);' +
    'if (-not $drive -or ([IO.DriveInfo]::new($drive)).DriveType -ne ''Fixed'' -or ' +
    '[IO.Path]::GetDirectoryName($pf.TrimEnd(''\'')) -ine $drive) { exit 1 };' +
    '$sid=[Security.Principal.SecurityIdentifier];' +
    '$trusted=@(''S-1-5-18'',''S-1-5-32-544'',''S-1-5-80-956008885-3418522649-1831038044-1853292631-2271478464'');' +
    'function Assert-Protected($item,$mask,$isRoot) {' +
    'if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw ''linked path'' };' +
    '$acl=Get-Acl -LiteralPath $item.FullName;' +
    'if ($acl.GetOwner($sid).Value -notin $trusted -or ' +
    '$null -eq ([Security.AccessControl.RawSecurityDescriptor]::new($acl.Sddl)).DiscretionaryAcl) { throw ''untrusted owner or ACL'' };' +
    'foreach ($ace in $acl.GetAccessRules($true,$true,$sid)) {' +
    'if ($ace.AccessControlType -ne ''Allow'' -or $ace.IdentityReference.Value -in $trusted) { continue };' +
    'if (($ace.PropagationFlags -band ''InheritOnly'') -and ($isRoot -or ' +
    '$ace.IdentityReference.Value -eq ''S-1-3-0'')) { continue };' +
    'if ([int]$ace.FileSystemRights -band $mask) { throw ''untrusted write access'' } } };' +
    'Assert-Protected (Get-Item -LiteralPath $drive -Force) 0x500d0150 $true;' +
    'Assert-Protected (Get-Item -LiteralPath $pf -Force) 0x500d0156 $false;' +
    '$hex=''' + PowerShellHex(RemoveBackslashUnlessRoot(ExpandFileName(AppDir))) + ''';' +
    '$bytes=New-Object byte[] ($hex.Length / 2);' +
    'for ($i=0; $i -lt $bytes.Length; $i++) { $bytes[$i]=[Convert]::ToByte($hex.Substring($i * 2, 2), 16) };' +
    '$app=[IO.Path]::GetFullPath([Text.Encoding]::BigEndianUnicode.GetString($bytes));' +
    '$prefix=$pf.TrimEnd([char]92) + [char]92;' +
    'if (-not $app.StartsWith($prefix,[StringComparison]::OrdinalIgnoreCase)) { exit 1 };' +
    '$cursor=[IO.DirectoryInfo]::new($pf);' +
    'foreach ($part in $app.Substring($prefix.Length).Split([char]92)) {' +
    '$cursor=[IO.DirectoryInfo]::new([IO.Path]::Combine($cursor.FullName,$part));' +
    'try { $attrs=[IO.File]::GetAttributes($cursor.FullName) } ' +
    'catch [IO.FileNotFoundException] { exit 0 } catch [IO.DirectoryNotFoundException] { exit 0 };' +
    'if (-not ($attrs -band [IO.FileAttributes]::Directory)) { exit 1 };' +
    'Assert-Protected $cursor 0x500d0156 $false };' +
    '$todo=[Collections.Generic.Stack[IO.FileSystemInfo]]::new(); $todo.Push($cursor); $count=0;' +
    'while ($todo.Count) {' +
    '$item=$todo.Pop(); if ((++$count) -gt 256) { exit 1 };' +
    'Assert-Protected $item 0x500d0156 $false;' +
    'if (-not $item.PSIsContainer -and $item.LinkType -eq ''HardLink'') { exit 1 };' +
    'if ($item.PSIsContainer) { Get-ChildItem -LiteralPath $item.FullName -Force | Select-Object -First 257 | ' +
    'ForEach-Object { $todo.Push($_) } } }; exit 0 } catch { exit 1 }';
  Result := Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -Command ' + QuoteWindowsArg(Code),
    ExpandConstant('{sys}'), SW_HIDE, ewWaitUntilTerminated, ExitCode) and (ExitCode = 0);
end;

function TrustedCurrentUserInstallFolder(const AppDir, UserSid: String): Boolean;
var
  Code: String;
  ExitCode: Integer;
begin
  Result := False;
  Code :=
    '$ErrorActionPreference=''Stop''; try {' +
    '$env:PSModulePath=[IO.Path]::Combine($PSHOME,''Modules'');' +
    '$hexPath=''' + PowerShellHex(RemoveBackslashUnlessRoot(ExpandFileName(AppDir))) + ''';' +
    '$hexSid=''' + PowerShellHex(UserSid) + ''';' +
    'function Decode($hex) { $bytes=New-Object byte[] ($hex.Length / 2); ' +
    'for ($i=0; $i -lt $bytes.Length; $i++) { $bytes[$i]=[Convert]::ToByte($hex.Substring($i * 2, 2), 16) }; ' +
    '[Text.Encoding]::BigEndianUnicode.GetString($bytes) };' +
    '$app=Decode $hexPath; $expected=Decode $hexSid;' +
    '$root=[Environment]::GetFolderPath(''LocalApplicationData'');' +
    'if (-not $root -or ' +
    '([IO.Path]::GetFullPath($app)).StartsWith($root.TrimEnd([char]92) + [char]92,[StringComparison]::OrdinalIgnoreCase) -eq $false) { exit 1 };' +
    '$cursor=[IO.DirectoryInfo]::new($app); while (-not $cursor.Exists) { ' +
    '$cursor=$cursor.Parent; if ($null -eq $cursor) { exit 1 } };' +
    'function Assert-UserOwned($item) {' +
    'if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw ''linked path'' };' +
    '$trusted=@($expected,''S-1-5-18'',''S-1-5-32-544'');' +
    '$acl=Get-Acl -LiteralPath $item.FullName; ' +
    'if ($acl.GetOwner([Security.Principal.SecurityIdentifier]).Value -notin $trusted -or ' +
    '$null -eq ([Security.AccessControl.RawSecurityDescriptor]::new($acl.Sddl)).DiscretionaryAcl) { throw ''untrusted owner or ACL'' };' +
    'foreach ($ace in $acl.GetAccessRules($true,$true,[Security.Principal.SecurityIdentifier])) {' +
    'if ($ace.AccessControlType -ne ''Allow'') { continue };' +
    'if (($ace.PropagationFlags -band ''InheritOnly'') -and $ace.IdentityReference.Value -eq ''S-1-3-0'') { continue };' +
    'if ($ace.IdentityReference.Value -notin $trusted -and ' +
    '([int]$ace.FileSystemRights -band 0x500d0156)) { throw ''untrusted write access'' } } };' +
    'if ([IO.File]::GetAttributes($root) -band [IO.FileAttributes]::ReparsePoint) { exit 1 };' +
    'while ($cursor.FullName.TrimEnd([char]92) -ine $root.TrimEnd([char]92)) {' +
    '$parent=$cursor.Parent; if ($null -eq $parent) { exit 1 }; Assert-UserOwned $cursor; $cursor=$parent };' +
    'try { $item=Get-Item -LiteralPath $app -Force } catch [Management.Automation.ItemNotFoundException] { exit 1 };' +
    'if (-not $item.PSIsContainer) { exit 1 };' +
    '$todo=[Collections.Generic.Stack[IO.FileSystemInfo]]::new(); $todo.Push($item); $count=0;' +
    'while ($todo.Count) { $item=$todo.Pop(); if ((++$count) -gt 256) { exit 1 }; Assert-UserOwned $item;' +
    'if (-not $item.PSIsContainer -and $item.LinkType -eq ''HardLink'') { exit 1 };' +
    'if ($item.PSIsContainer) { Get-ChildItem -LiteralPath $item.FullName -Force | Select-Object -First 257 | ' +
    'ForEach-Object { $todo.Push($_) } } }; exit 0 } catch { exit 1 }';
  Result := Exec(ExpandConstant('{sys}\WindowsPowerShell\v1.0\powershell.exe'),
    '-NoProfile -NonInteractive -Command ' + QuoteWindowsArg(Code),
    ExpandConstant('{sys}'), SW_HIDE, ewWaitUntilTerminated, ExitCode) and (ExitCode = 0);
end;

function TaskScript: String;
var
  Script: String;
begin
  Script := '';
  AddScriptLine(Script, 'Option Explicit');
  AddScriptLine(Script, 'Const TaskNotFound = -2147024894');
  AddScriptLine(Script, 'Dim service, root, existing, definition, trigger, action, errorCode, fso, shell, whoami, sidText, sidPattern, csvSidPattern, sidMatch');
  AddScriptLine(Script, 'Dim Mode, ExpectedPath, PreviousPath, ExpectedSid, ExpectedTaskName, WhoamiPath, TaskName, ProductIdentity, ProductDescription, TaskPrefix, currentSid');
  AddScriptLine(Script, 'Dim LegacyPath, LegacyTaskName, isUninstall, prior, legacyPrior, created, createdXml, removed, rollbackOk');
  AddScriptLine(Script, 'If WScript.Arguments.Count <> 11 Then WScript.Quit 26');
  AddScriptLine(Script, 'Mode = WScript.Arguments(0)');
  AddScriptLine(Script, 'ExpectedPath = WScript.Arguments(1)');
  AddScriptLine(Script, 'PreviousPath = WScript.Arguments(2)');
  AddScriptLine(Script, 'ExpectedSid = WScript.Arguments(3)');
  AddScriptLine(Script, 'ExpectedTaskName = WScript.Arguments(4)');
  AddScriptLine(Script, 'WhoamiPath = WScript.Arguments(5)');
  AddScriptLine(Script, 'ProductIdentity = WScript.Arguments(6)');
  AddScriptLine(Script, 'ProductDescription = WScript.Arguments(7)');
  AddScriptLine(Script, 'TaskName = WScript.Arguments(8)');
  AddScriptLine(Script, 'TaskPrefix = WScript.Arguments(9)');
  AddScriptLine(Script, 'LegacyPath = WScript.Arguments(10)');
  AddScriptLine(Script, 'Set sidPattern = New RegExp');
  AddScriptLine(Script, 'sidPattern.Pattern = "^S-1-[0-9]+(-[0-9]+)+$"');
  AddScriptLine(Script, 'isUninstall = (Mode = "validate-uninstall" Or Mode = "uninstall-delete")');
  AddScriptLine(Script, 'If isUninstall Or Mode = "validate-setup" Or Mode = "setup-delete" Then');
  AddScriptLine(Script, '  If ExpectedSid = "" Or ExpectedTaskName = "" Then WScript.Quit 25');
  AddScriptLine(Script, '  If Not sidPattern.Test(ExpectedSid) Then WScript.Quit 25');
  AddScriptLine(Script, '  currentSid = ExpectedSid');
  AddScriptLine(Script, 'Else');
  AddScriptLine(Script, '  Set shell = CreateObject("WScript.Shell")');
  AddScriptLine(Script, '  Set whoami = shell.Exec("""" & WhoamiPath & """ /user /fo csv /nh")');
  AddScriptLine(Script, '  sidText = whoami.StdOut.ReadAll');
  AddScriptLine(Script, '  If whoami.ExitCode <> 0 Then WScript.Quit 24');
  AddScriptLine(Script, '  Set csvSidPattern = New RegExp');
  AddScriptLine(Script, '  csvSidPattern.Pattern = """(S-1-[0-9]+(-[0-9]+)+)"""');
  AddScriptLine(Script, '  Set sidMatch = csvSidPattern.Execute(sidText)');
  AddScriptLine(Script, '  If sidMatch.Count <> 1 Then WScript.Quit 24');
  AddScriptLine(Script, '  currentSid = sidMatch(0).SubMatches(0)');
  AddScriptLine(Script, 'End If');
  AddScriptLine(Script, 'LegacyTaskName = TaskPrefix & currentSid');
  AddScriptLine(Script, 'If ExpectedSid <> "" And Not SameText(ExpectedSid, currentSid) Then WScript.Quit 25');
  AddScriptLine(Script, 'If Not SameText(ExpectedTaskName, TaskName) Then');
  AddScriptLine(Script, '  If Not (isUninstall And SameText(ExpectedTaskName, LegacyTaskName)) Then WScript.Quit 25');
  AddScriptLine(Script, 'End If');
  AddScriptLine(Script, 'ExpectedSid = currentSid');
  AddScriptLine(Script, 'If Mode = "verify-identity" Then WScript.Quit 0');
  AddScriptLine(Script, 'Set fso = CreateObject("Scripting.FileSystemObject")');
  AddScriptLine(Script, 'Const StartupArguments = "--thermal-sign-in"');
  AddScriptLine(Script, 'Function SameText(LeftValue, RightValue)');
  AddScriptLine(Script, '  SameText = (StrComp(CStr(LeftValue), CStr(RightValue), 1) = 0)');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Function WqlLiteral(Value)');
  AddScriptLine(Script, '  WqlLiteral = "''" & Replace(Replace(CStr(Value), Chr(92), Chr(92) & Chr(92)), "''", Chr(92) & "''") & "''"');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Function ResolveAccountSid(Identity)');
  AddScriptLine(Script, '  Dim slashAt, accountDomain, accountName, query, accounts, account, count');
  AddScriptLine(Script, '  ResolveAccountSid = ""');
  AddScriptLine(Script, '  If sidPattern.Test(CStr(Identity)) Then ResolveAccountSid = CStr(Identity): Exit Function');
  AddScriptLine(Script, '  slashAt = InStrRev(CStr(Identity), "\")');
  AddScriptLine(Script, '  If slashAt <= 1 Or slashAt = Len(CStr(Identity)) Then Exit Function');
  AddScriptLine(Script, '  accountDomain = Left(CStr(Identity), slashAt - 1)');
  AddScriptLine(Script, '  accountName = Mid(CStr(Identity), slashAt + 1)');
  AddScriptLine(Script, '  query = "SELECT SID FROM Win32_UserAccount WHERE Domain=" & WqlLiteral(accountDomain) & " AND Name=" & WqlLiteral(accountName)');
  AddScriptLine(Script, '  On Error Resume Next');
  AddScriptLine(Script, '  Set accounts = GetObject("winmgmts:root\cimv2").ExecQuery(query)');
  AddScriptLine(Script, '  If Err.Number <> 0 Then Err.Clear: On Error GoTo 0: Exit Function');
  AddScriptLine(Script, '  For Each account In accounts');
  AddScriptLine(Script, '    count = count + 1');
  AddScriptLine(Script, '    ResolveAccountSid = CStr(account.SID)');
  AddScriptLine(Script, '  Next');
  AddScriptLine(Script, '  If Err.Number <> 0 Or count <> 1 Then ResolveAccountSid = ""');
  AddScriptLine(Script, '  Err.Clear');
  AddScriptLine(Script, '  On Error GoTo 0');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Function IsOwned(candidate, allowUnmarked)');
  AddScriptLine(Script, '  Dim candidateAction, candidateTrigger, ownedPath, xml, principalNodes, triggerNodes, registered, taskSource, actionPath, workDir, isHelper');
  AddScriptLine(Script, '  On Error Resume Next');
  AddScriptLine(Script, '  IsOwned = False');
  AddScriptLine(Script, '  taskSource = CStr(candidate.RegistrationInfo.Source)');
  AddScriptLine(Script, '  registered = SameText(taskSource, ProductIdentity) And SameText(candidate.RegistrationInfo.Description, ProductDescription)');
  AddScriptLine(Script, '  If Err.Number <> 0 Then Exit Function');
  AddScriptLine(Script, '  If Not registered Then');
  AddScriptLine(Script, '    If Not allowUnmarked Or taskSource <> "" Then Exit Function');
  AddScriptLine(Script, '  End If');
  AddScriptLine(Script, '  If candidate.Actions.Count <> 1 Then Exit Function');
  AddScriptLine(Script, '  Set candidateAction = candidate.Actions.Item(1)');
  AddScriptLine(Script, '  If Err.Number <> 0 Or candidateAction.Type <> 0 Then Err.Clear: Exit Function');
  AddScriptLine(Script, '  actionPath = CStr(candidateAction.Path)');
  AddScriptLine(Script, '  workDir = CStr(candidateAction.WorkingDirectory)');
  AddScriptLine(Script, '  If Err.Number <> 0 Then Exit Function');
  AddScriptLine(Script, '  If Not registered And Left(actionPath, 1) = Chr(34) And Right(actionPath, 1) = Chr(34) Then actionPath = Mid(actionPath, 2, Len(actionPath) - 2)');
  AddScriptLine(Script, '  ownedPath = SameText(actionPath, ExpectedPath) Or (PreviousPath <> "" And SameText(actionPath, PreviousPath))');
  AddScriptLine(Script, '  If Not registered Then ownedPath = ownedPath Or SameText(actionPath, LegacyPath)');
  AddScriptLine(Script, '  isHelper = registered And SameText(actionPath, ExpectedPath) And CStr(candidateAction.Arguments) = StartupArguments');
  AddScriptLine(Script, '  If Not isHelper And (Not ownedPath Or CStr(candidateAction.Arguments) <> "") Then Exit Function');
  AddScriptLine(Script, '  If Not SameText(workDir, fso.GetParentFolderName(actionPath)) Then');
  AddScriptLine(Script, '    If registered Or workDir <> "" Then Exit Function');
  AddScriptLine(Script, '  End If');
  AddScriptLine(Script, '  If candidate.Triggers.Count <> 1 Then Exit Function');
  AddScriptLine(Script, '  Set candidateTrigger = candidate.Triggers.Item(1)');
  AddScriptLine(Script, '  If Err.Number <> 0 Or candidateTrigger.Type <> 9 Then Err.Clear: Exit Function');
  AddScriptLine(Script, '  If candidate.Principal.LogonType <> 3 Then Exit Function');
  AddScriptLine(Script, '  If candidate.Principal.RunLevel <> 0 Then');
  AddScriptLine(Script, '    If Not registered Or candidate.Principal.RunLevel <> 1 Then Exit Function');
  AddScriptLine(Script, '  End If');
  AddScriptLine(Script, '  Set xml = CreateObject("Msxml2.DOMDocument.6.0")');
  AddScriptLine(Script, '  xml.async = False');
  AddScriptLine(Script, '  If Not xml.loadXML(candidate.XmlText) Then Exit Function');
  AddScriptLine(Script, '  xml.setProperty "SelectionNamespaces", "xmlns:t=''http://schemas.microsoft.com/windows/2004/02/mit/task''"');
  AddScriptLine(Script, '  Set principalNodes = xml.selectNodes("/t:Task/t:Principals/t:Principal/t:UserId")');
  AddScriptLine(Script, '  Set triggerNodes = xml.selectNodes("/t:Task/t:Triggers/t:LogonTrigger/t:UserId")');
  AddScriptLine(Script, '  If principalNodes.Length <> 1 Then Exit Function');
  AddScriptLine(Script, '  If Not SameText(ResolveAccountSid(principalNodes.Item(0).Text), ExpectedSid) Then Exit Function');
  AddScriptLine(Script, '  If triggerNodes.Length = 1 Then');
  AddScriptLine(Script, '    If Not SameText(ResolveAccountSid(triggerNodes.Item(0).Text), ExpectedSid) Then Exit Function');
  AddScriptLine(Script, '  ElseIf registered Or triggerNodes.Length <> 0 Then');
  AddScriptLine(Script, '    Exit Function');
  AddScriptLine(Script, '  End If');
  AddScriptLine(Script, '  If Err.Number <> 0 Then Err.Clear: Exit Function');
  AddScriptLine(Script, '  IsOwned = True');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Function ReadTask(name, ByRef task)');
  AddScriptLine(Script, '  On Error Resume Next');
  AddScriptLine(Script, '  Set task = root.GetTask(name)');
  AddScriptLine(Script, '  ReadTask = Err.Number');
  AddScriptLine(Script, '  Err.Clear');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Function Snapshot(name, allowUnmarked)');
  AddScriptLine(Script, '  Dim task, readError');
  AddScriptLine(Script, '  readError = ReadTask(name, task)');
  AddScriptLine(Script, '  If readError = TaskNotFound Then Snapshot = Array("", "", 3): Exit Function');
  AddScriptLine(Script, '  If readError <> 0 Then WScript.Quit 20');
  AddScriptLine(Script, '  If Not IsOwned(task.Definition, allowUnmarked) Then WScript.Quit 21');
  AddScriptLine(Script, '  Snapshot = Array(CStr(task.Xml), task.Definition.Principal.UserId, task.Definition.Principal.LogonType)');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Function RemoveTask(name, expectedXml)');
  AddScriptLine(Script, '  Dim task, readError, deleteError, queryError, actualXml');
  AddScriptLine(Script, '  On Error Resume Next');
  AddScriptLine(Script, '  RemoveTask = False');
  AddScriptLine(Script, '  readError = ReadTask(name, task)');
  AddScriptLine(Script, '  If readError = TaskNotFound Then RemoveTask = True: Exit Function');
  AddScriptLine(Script, '  If readError <> 0 Or expectedXml = "" Then Exit Function');
  AddScriptLine(Script, '  actualXml = CStr(task.Xml)');
  AddScriptLine(Script, '  If Err.Number <> 0 Or actualXml <> expectedXml Then Exit Function');
  AddScriptLine(Script, '  root.DeleteTask name, 0');
  AddScriptLine(Script, '  deleteError = Err.Number');
  AddScriptLine(Script, '  Err.Clear');
  AddScriptLine(Script, '  queryError = ReadTask(name, task)');
  AddScriptLine(Script, '  RemoveTask = (deleteError = 0 And queryError = TaskNotFound)');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Function RestoreTask(name, saved)');
  AddScriptLine(Script, '  Dim task, readError');
  AddScriptLine(Script, '  On Error Resume Next');
  AddScriptLine(Script, '  RestoreTask = False');
  AddScriptLine(Script, '  readError = ReadTask(name, task)');
  AddScriptLine(Script, '  If readError = TaskNotFound Then');
  AddScriptLine(Script, '    If saved(0) = "" Then RestoreTask = True: Exit Function');
  AddScriptLine(Script, '    root.RegisterTask name, saved(0), 2, saved(1), Empty, saved(2)');
  AddScriptLine(Script, '    If Err.Number <> 0 Then Exit Function');
  AddScriptLine(Script, '    readError = ReadTask(name, task)');
  AddScriptLine(Script, '  End If');
  AddScriptLine(Script, '  If readError <> 0 Then Exit Function');
  AddScriptLine(Script, '  RestoreTask = (saved(0) <> "" And CStr(task.Xml) = saved(0))');
  AddScriptLine(Script, '  If Err.Number <> 0 Then RestoreTask = False');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Function RestorePrior()');
  AddScriptLine(Script, '  Dim standardRestored, legacyRestored');
  AddScriptLine(Script, '  standardRestored = True');
  AddScriptLine(Script, '  If SameText(ExpectedTaskName, TaskName) Then standardRestored = RestoreTask(TaskName, prior)');
  AddScriptLine(Script, '  legacyRestored = RestoreTask(LegacyTaskName, legacyPrior)');
  AddScriptLine(Script, '  RestorePrior = standardRestored And legacyRestored');
  AddScriptLine(Script, 'End Function');
  AddScriptLine(Script, 'Set service = CreateObject("Schedule.Service")');
  AddScriptLine(Script, 'service.Connect');
  AddScriptLine(Script, 'Set root = service.GetFolder("\")');
  AddScriptLine(Script, 'If Err.Number <> 0 Then WScript.Quit 20');
  AddScriptLine(Script, 'If SameText(ExpectedTaskName, TaskName) Then prior = Snapshot(TaskName, Not isUninstall)');
  AddScriptLine(Script, 'legacyPrior = Snapshot(LegacyTaskName, False)');
  AddScriptLine(Script, 'If Mode = "validate-setup" Or Mode = "validate-uninstall" Then WScript.Quit 0');
  AddScriptLine(Script, 'If Mode <> "create" And Mode <> "setup-delete" And Mode <> "uninstall-delete" Then WScript.Quit 26');
  AddScriptLine(Script, 'If Mode = "create" Then');
  AddScriptLine(Script, '  Set definition = service.NewTask(0)');
  AddScriptLine(Script, '  definition.RegistrationInfo.Source = ProductIdentity');
  AddScriptLine(Script, '  definition.RegistrationInfo.Description = ProductDescription');
  AddScriptLine(Script, '  definition.Principal.UserId = currentSid');
  AddScriptLine(Script, '  definition.Principal.LogonType = 3');
  AddScriptLine(Script, '  definition.Principal.RunLevel = 1');
  AddScriptLine(Script, '  definition.Settings.Enabled = True');
  AddScriptLine(Script, '  definition.Settings.AllowDemandStart = True');
  AddScriptLine(Script, '  definition.Settings.DisallowStartIfOnBatteries = False');
  AddScriptLine(Script, '  definition.Settings.StopIfGoingOnBatteries = False');
  AddScriptLine(Script, '  definition.Settings.ExecutionTimeLimit = "PT0S"');
  AddScriptLine(Script, '  Set trigger = definition.Triggers.Create(9)');
  AddScriptLine(Script, '  trigger.UserId = currentSid');
  AddScriptLine(Script, '  Set action = definition.Actions.Create(0)');
  AddScriptLine(Script, '  action.Path = ExpectedPath');
  AddScriptLine(Script, '  action.Arguments = StartupArguments');
  AddScriptLine(Script, '  action.WorkingDirectory = fso.GetParentFolderName(ExpectedPath)');
  AddScriptLine(Script, 'End If');
  AddScriptLine(Script, 'removed = True');
  AddScriptLine(Script, 'If SameText(ExpectedTaskName, TaskName) Then removed = RemoveTask(TaskName, prior(0))');
  AddScriptLine(Script, 'If removed Then removed = RemoveTask(LegacyTaskName, legacyPrior(0))');
  AddScriptLine(Script, 'If Not removed Then');
  AddScriptLine(Script, '  rollbackOk = RestorePrior()');
  AddScriptLine(Script, '  If rollbackOk Then WScript.Quit 34 Else WScript.Quit 35');
  AddScriptLine(Script, 'End If');
  AddScriptLine(Script, 'If Mode = "create" Then');
  AddScriptLine(Script, '  On Error Resume Next');
  AddScriptLine(Script, '  Set created = root.RegisterTaskDefinition(TaskName, definition, 2, currentSid, Empty, 3)');
  AddScriptLine(Script, '  errorCode = Err.Number');
  AddScriptLine(Script, '  Err.Clear');
  AddScriptLine(Script, '  On Error GoTo 0');
  AddScriptLine(Script, '  If errorCode <> 0 Then');
  AddScriptLine(Script, '    rollbackOk = RestorePrior()');
  AddScriptLine(Script, '    If rollbackOk Then WScript.Quit 30 Else WScript.Quit 31');
  AddScriptLine(Script, '  End If');
  AddScriptLine(Script, '  On Error Resume Next');
  AddScriptLine(Script, '  createdXml = CStr(created.Xml)');
  AddScriptLine(Script, '  errorCode = Err.Number');
  AddScriptLine(Script, '  Err.Clear');
  AddScriptLine(Script, '  On Error GoTo 0');
  AddScriptLine(Script, '  PreviousPath = ""');
  AddScriptLine(Script, '  If errorCode = 0 Then errorCode = ReadTask(TaskName, existing)');
  AddScriptLine(Script, '  If errorCode = 0 Then');
  AddScriptLine(Script, '    If IsOwned(existing.Definition, False) And existing.Definition.Principal.RunLevel = 1 And existing.Definition.Actions.Item(1).Arguments = StartupArguments Then WScript.Quit 0');
  AddScriptLine(Script, '  End If');
  AddScriptLine(Script, '  removed = RemoveTask(TaskName, createdXml)');
  AddScriptLine(Script, '  rollbackOk = RestorePrior()');
  AddScriptLine(Script, '  If removed And rollbackOk Then WScript.Quit 32 Else WScript.Quit 33');
  AddScriptLine(Script, 'End If');
  AddScriptLine(Script, 'WScript.Quit 0');
  Result := Script;
end;

function AllowOriginalUserFileRead(const Path: String): Boolean;
var
  ResultCode: Integer;
begin
  if not IsAdmin then begin
    Result := True;
    Exit;
  end;
  { The generated script stays protected even across accounts. }
  Result := Exec(ExpandConstant('{sys}\icacls.exe'),
    QuoteWindowsArg(Path) + ' /grant *S-1-5-11:R',
    ExpandConstant('{sys}'), SW_HIDE, ewWaitUntilTerminated, ResultCode) and
    (ResultCode = 0);
end;

function RunTaskMutation(const Mode, ExpectedSid, ExpectedName: String;
  const AsOriginalUser: Boolean; var OwnerSid, TaskName, Failure: String): Boolean;
var
  ResultCode: Integer;
  ScriptPath, PreviousPath, Parameters: String;
begin
  OwnerSid := '';
  TaskName := '';
  Failure := '';
  TaskOutcomeUncertain := False;
  ScriptPath := ExpandConstant('{tmp}\LCDSirPlus-Task.vbs');
  PreviousPath := '';
  if PreviousInstallDir <> '' then
    PreviousPath := AddBackslash(PreviousInstallDir) + 'LCDSirPlus.exe';
  try
    if not SaveStringToFile(ScriptPath, TaskScript, False) or
        (AsOriginalUser and not AllowOriginalUserFileRead(ScriptPath)) then begin
      Failure := 'could not prepare the Windows Task Scheduler check';
      Result := False;
      Exit;
    end;
    { The legacy task can point at the historical 0.3.0 portable folder. }
    Parameters := QuoteWindowsArg(ScriptPath) + ' ' + QuoteWindowsArg(Mode) +
      ' ' + QuoteWindowsArg(ExpandConstant('{app}\LCDSirPlus.exe')) +
      ' ' + QuoteWindowsArg(PreviousPath) + ' ' + QuoteWindowsArg(ExpectedSid) +
      ' ' + QuoteWindowsArg(ExpectedName) + ' ' + QuoteWindowsArg(ExpandConstant('{sys}\whoami.exe')) +
      ' ' + QuoteWindowsArg('{#TaskIdentity}') +
      ' ' + QuoteWindowsArg('{#TaskDescription}') +
      ' ' + QuoteWindowsArg('{#StartupTaskName}') +
      ' ' + QuoteWindowsArg('{#LegacyStartupTaskPrefix}') +
      ' ' + QuoteWindowsArg(ExpandConstant('{commonpf64}\LCDSirPlus-0.3.0-win-x64-portable\LCDSirPlus.exe'));
    if AsOriginalUser then
      Result := ExecAsOriginalUser(ExpandConstant('{sys}\wscript.exe'),
        Parameters, ExpandConstant('{sys}'), SW_HIDE,
        ewWaitUntilTerminated, ResultCode)
    else
      Result := Exec(ExpandConstant('{sys}\wscript.exe'),
        Parameters, ExpandConstant('{tmp}'), SW_HIDE,
        ewWaitUntilTerminated, ResultCode);
  except
    Failure := 'could not start the Windows Task Scheduler check: ' + GetExceptionMessage;
    TaskOutcomeUncertain := (Mode = 'create') or (Mode = 'setup-delete');
    DeleteFile(ScriptPath);
    Result := False;
    Exit;
  end;
  DeleteFile(ScriptPath);
  if not Result then
    Failure := 'could not start the Windows Task Scheduler check'
  else if ResultCode = 20 then begin
    Failure := 'Windows could not read the existing LCDSirPlus startup task';
    Result := False;
  end
  else if ResultCode = 21 then begin
    Failure := 'a different task is using the LCDSirPlus startup task name; that task was not changed';
    Result := False;
  end
  else if ResultCode = 22 then begin
    Failure := 'Windows refused to update the verified LCDSirPlus startup task';
    Result := False;
  end
  else if ResultCode = 23 then begin
    Failure := 'Windows could not confirm the LCDSirPlus startup task after the requested change';
    Result := False;
  end
  else if ResultCode = 24 then begin
    Failure := 'the Windows account that started setup could not be identified';
    Result := False;
  end
  else if ResultCode = 25 then begin
    Failure := 'the saved Windows account or task name does not match this installation';
    Result := False;
  end
  else if ResultCode = 30 then begin
    Failure := 'Windows refused to recreate the task; the previous task state was restored';
    Result := False;
  end
  else if ResultCode = 31 then begin
    TaskOutcomeUncertain := True;
    Failure := 'Windows refused to update the task, and setup could not restore the previous task or remove the new task';
    Result := False;
  end
  else if ResultCode = 32 then begin
    Failure := 'Windows could not confirm the new task; the previous task state was restored';
    Result := False;
  end
  else if ResultCode = 33 then begin
    TaskOutcomeUncertain := True;
    Failure := 'Windows could not confirm the updated task, and setup could not restore the previous task or remove the new task';
    Result := False;
  end
  else if ResultCode = 34 then begin
    Failure := 'Windows could not remove the verified tasks; the previous task state was restored';
    Result := False;
  end
  else if ResultCode = 35 then begin
    TaskOutcomeUncertain := True;
    Failure := 'Windows could not remove the verified tasks, and setup could not restore all previous tasks';
    Result := False;
  end
  else if ResultCode <> 0 then begin
    TaskOutcomeUncertain := (Mode = 'create') or (Mode = 'setup-delete');
    Failure := Format('the Windows Task Scheduler check failed with exit code %d', [ResultCode]);
    Result := False;
  end;
  if Result then begin
    OwnerSid := ExpectedSid;
    TaskName := ExpectedName;
  end;
end;

function OriginalUserHasRegistration(var QueryFailure: Boolean): Boolean;
var
  ResultCode: Integer;
  ScriptPath, Parameters: String;
begin
  QueryFailure := False;
  ScriptPath := ExpandConstant('{tmp}\LCDSirPlus-Scope.vbs');
  if not SaveStringToFile(ScriptPath,
      'Option Explicit' + #13#10 +
      'Dim shell, value, errorCode' + #13#10 +
      'If WScript.Arguments.Count <> 1 Then WScript.Quit 4' + #13#10 +
      'Set shell = CreateObject("WScript.Shell")' + #13#10 +
      'On Error Resume Next' + #13#10 +
      'value = shell.RegRead(WScript.Arguments(0))' + #13#10 +
      'errorCode = Err.Number' + #13#10 +
      'On Error GoTo 0' + #13#10 +
      'If errorCode = 0 Then WScript.Quit 0' + #13#10 +
      'If errorCode = -2147024894 Then WScript.Quit 2' + #13#10 +
      'WScript.Quit 3' + #13#10, False) or
      not AllowOriginalUserFileRead(ScriptPath) then begin
    QueryFailure := True;
    Result := False;
    Exit;
  end;
  Parameters := QuoteWindowsArg(ScriptPath) + ' ' +
    QuoteWindowsArg('HKCU\{#UninstallKey}\DisplayName');
  Result := ExecAsOriginalUser(ExpandConstant('{sys}\wscript.exe'),
    Parameters, ExpandConstant('{sys}'), SW_HIDE,
    ewWaitUntilTerminated, ResultCode);
  DeleteFile(ScriptPath);
  if not Result then begin
    QueryFailure := True;
    Result := False;
  end
  else if ResultCode = 0 then
    Result := True
  else if ResultCode = 2 then
    Result := False
  else begin
    QueryFailure := True;
    Result := False;
  end;
end;

function RollbackPreparedMetadata: Boolean;
var
  CachePath, OwnerPath: String;
begin
  Result := True;
  CachePath := ExpandConstant('{app}\installer\LCDSirPlus-Setup.exe');
  OwnerPath := OwnerMetadataPath(ExpandConstant('{app}'));
  if not SourceIsCache then begin
    if HadPriorCache then begin
      if not CopyFileAtomic(PriorCacheCopy, CachePath) then
        Result := False;
    end
    else begin
      if FileExists(CachePath) and not DeleteFile(CachePath) then
        Result := False;
    end;
  end;
  if not PreserveMachineStartup and not TaskOutcomeUncertain then begin
    if HadPriorOwner then begin
      if not CopyFileAtomic(PriorOwnerCopy, OwnerPath) then
        Result := False;
    end
    else if FileExists(OwnerPath) and not DeleteFile(OwnerPath) then
      Result := False;
  end;
  RemoveDir(ExtractFileDir(CachePath));
end;

function NeedRestart: Boolean;
begin
  Result := PawnIONeedsRestart;
end;

function PawnIOInstalled: Boolean;
begin
  Result := RegKeyExists(HKLM64, 'SYSTEM\CurrentControlSet\Services\PawnIO') or
    RegKeyExists(HKLM64, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO') or
    RegKeyExists(HKLM32, 'Software\Microsoft\Windows\CurrentVersion\Uninstall\PawnIO');
end;

function EnsurePawnIO: String;
var
  Installer: String;
  ExitCode: Integer;
begin
  Result := '';
  if PawnIOInstalled then begin
    Log('PawnIO already detected; leaving the existing installation unchanged.');
    Exit;
  end;
  try
    ExtractTemporaryFile('{#PawnIOSetup}');
    Installer := ExpandConstant('{tmp}\{#PawnIOSetup}');
    if CompareText(GetSHA256OfFile(Installer), '{#PawnIOHash}') <> 0 then begin
      Result := 'Setup refused to run the bundled PawnIO installer because verification failed.';
      Exit;
    end;
    if PawnIOInstalled then
      Exit;
    Log('PawnIO was not detected; running the bundled signed installer.');
    if not Exec(Installer, '-install -silent', ExpandConstant('{tmp}'),
        SW_HIDE, ewWaitUntilTerminated, ExitCode) then
      Result := 'Windows could not start the bundled PawnIO installer.'
    else if ExitCode = 3010 then
      PawnIONeedsRestart := True
    else if (ExitCode <> 0) or not PawnIOInstalled then
      Result := Format('Setup could not confirm PawnIO installation (exit code %d).', [ExitCode]);
  except
    Result := 'Setup could not prepare the bundled PawnIO installer: ' + GetExceptionMessage;
  end;
end;

function PrepareToInstall(var NeedsRestart: Boolean): String;
var
  QueryFailure, SameScopeExists, HasMetadata, HasOwner, VerifiedUser: Boolean;
  AppDir, SavedOwnerSid, OwnerSid, TaskName, Failure, PreviousTasks,
    CachePath, OwnerPath: String;
begin
  Result := '';
  PreviousInstallDir := '';
  PreserveMachineStartup := False;
  SameScopeExists := RegKeyExists(ScopeRoot, UninstallKey);
  if SameScopeExists then begin
    if not ReadRegisteredInstallDir(ScopeRoot, PreviousInstallDir) then begin
      Result := 'Windows has an incomplete LCDSirPlus entry in Settings > Apps > Installed apps. ' +
        'No installed files or startup task were changed. Uninstall that entry, then run LCDSirPlus Setup again.';
      Exit;
    end;
  end;
  AppDir := ExpandConstant('{app}');
  if LegacyCurrentUserRepair then begin
    if not SameScopeExists or
        (CompareText(RemoveBackslashUnlessRoot(ExpandFileName(PreviousInstallDir)),
          RemoveBackslashUnlessRoot(ExpandFileName(AppDir))) <> 0) or
        not TrustedCurrentUserInstallFolder(AppDir, CurrentUserSid) then begin
      Result := 'Setup could not verify the registered current-user installation folder. ' +
        'No files, task, or registration were changed.';
      Exit;
    end;
    PreserveMachineStartup := True;
  end
  else if not TrustedMachineInstallFolder(AppDir) then begin
    Result := 'All-users setup requires the default folder or the registered protected folder under Program Files. ' +
      'No installed files or startup task were changed.';
    Exit;
  end;
  if (not LegacyCurrentUserRepair) and
      (FileExists(AddBackslash(AppDir) + 'INSTALL-MANIFEST.txt') or
      FileExists(AddBackslash(AppDir) + 'Install.ps1') or
      FileExists(AddBackslash(AppDir) + 'Uninstall.ps1')) then begin
    Result := 'A previous LCDSirPlus installation exists at ' + AppDir + '. ' +
      'No files or startup task were changed. Cancel setup and run powershell.exe -NoProfile -File "' +
      AddBackslash(AppDir) + 'Uninstall.ps1" -InstallRoot "' + AppDir +
      '" first, then run LCDSirPlus Setup again. Automatic migration is not supported.';
    Exit;
  end;

  if SameScopeExists then begin
    if CompareText(RemoveBackslashUnlessRoot(ExpandFileName(PreviousInstallDir)),
        RemoveBackslashUnlessRoot(ExpandFileName(AppDir))) <> 0 then begin
      Result := 'To repair LCDSirPlus, use the existing installation folder: ' + PreviousInstallDir + '.';
      Exit;
    end;
    HasMetadata := ReadOwnerMetadata(PreviousInstallDir, SavedOwnerSid, TaskName);
    HasOwner := ReadOwnerBinding(ScopeRoot, PreviousInstallDir, OwnerSid);
    PreserveMachineStartup := (not HasMetadata and not HasOwner) or
      (HasMetadata and HasOwner and (CompareText(SavedOwnerSid, OwnerSid) <> 0));
    if HasOwner then
      SavedOwnerSid := OwnerSid
    else if not HasMetadata then
      SavedOwnerSid := '';
  end;
  if LegacyCurrentUserRepair then
    PreserveMachineStartup := True;

  if LegacyCurrentUserRepair then
    CurrentTaskName := ''
  else if not PreserveMachineStartup then begin
    VerifiedUser := ReadSetupOwnerSid(CurrentUserSid);
    CurrentTaskName := '{#StartupTaskName}';
    if VerifiedUser and ((SavedOwnerSid = '') or
        (CompareText(SavedOwnerSid, CurrentUserSid) = 0)) then
      VerifiedUser := RunTaskMutation('verify-identity', CurrentUserSid, CurrentTaskName,
        True, OwnerSid, TaskName, Failure)
    else
      VerifiedUser := False;
    if not VerifiedUser then begin
      if SameScopeExists then
        PreserveMachineStartup := True
      else begin
        Result := 'Setup could not verify the Windows account for this installation. ' +
          'No installed files or startup task were changed. Start setup again from the original account''s normal Windows desktop and retry.';
        Exit;
      end;
    end;
  end;

  if (not LegacyCurrentUserRepair) and (not SameScopeExists) then begin
    if OriginalUserHasRegistration(QueryFailure) then begin
      Result := 'LCDSirPlus is already installed for this Windows account. ' +
        'That installation and its startup task were left unchanged. Uninstall the current-user copy from Settings > Apps > Installed apps, then run LCDSirPlus Setup again.';
      Exit;
    end;
    if QueryFailure then begin
      Result := 'Setup could not check LCDSirPlus in Settings > Apps > Installed apps for this Windows account. ' +
        'No installed files or startup task were changed. Start setup again from this account''s normal Windows desktop and retry.';
      Exit;
    end;
  end;

  if LegacyCurrentUserRepair then
    Log('Repairing the registered current-user installation without machine registration, PawnIO, or task changes.')
  else if PreserveMachineStartup then begin
    Log('Upgrading all-users program files without changing the saved startup task or owner records.');
    if RegQueryStringValue(HKLM64, UninstallKey, 'Inno Setup: Selected Tasks', PreviousTasks) then begin
      if Pos(',startup,', ',' + Lowercase(PreviousTasks) + ',') <> 0 then
        WizardSelectTasks('startup')
      else
        WizardSelectTasks('!startup');
    end;
  end
  else if WizardIsTaskSelected('startup') and
      not RunTaskMutation('verify-identity', CurrentUserSid, CurrentTaskName,
        False, OwnerSid, TaskName, Failure) then begin
    Result := 'Administrator startup requires approval from the same Windows account that is signed in. ' +
      'Clear the startup option to install without a startup task, or sign in with the administrator account that should own it.';
    Exit;
  end
  else if not RunTaskMutation('validate-setup', CurrentUserSid, CurrentTaskName,
      False, OwnerSid, TaskName, Failure) then begin
    Result := 'Setup could not safely update the ''LCDSirPlus startup task'' in Task Scheduler > Task Scheduler Library: ' +
      Failure + '. The existing task and installed files were left unchanged. Do not delete the task unless you have verified that it belongs to LCDSirPlus. Correct the Windows error, then run LCDSirPlus Setup again.';
    Exit;
  end;

  CachePath := ExpandConstant('{app}\installer\LCDSirPlus-Setup.exe');
  OwnerPath := OwnerMetadataPath(ExpandConstant('{app}'));
  SourceIsCache := CompareText(ExpandFileName(ExpandConstant('{srcexe}')),
    ExpandFileName(CachePath)) = 0;
  HadPriorCache := FileExists(CachePath);
  HadPriorOwner := FileExists(OwnerPath);
  PriorCacheCopy := ExpandConstant('{tmp}\LCDSirPlus-Setup.previous.exe');
  PriorOwnerCopy := ExpandConstant('{tmp}\LCDSirPlus-Owner.previous.txt');
  DeleteFile(PriorCacheCopy);
  DeleteFile(PriorOwnerCopy);
  if HadPriorCache and not SourceIsCache and
      not CopyFile(CachePath, PriorCacheCopy, False) then
    Result := 'Setup could not preserve the existing repair file before updating the ''LCDSirPlus startup task''. No startup task was changed. Close setup and retry.'
  else if not PreserveMachineStartup and HadPriorOwner and
      not CopyFile(OwnerPath, PriorOwnerCopy, False) then
    Result := 'Setup could not preserve the existing uninstall details before updating the ''LCDSirPlus startup task''. No startup task was changed. Close setup and retry.';
  if (Result = '') and not LegacyCurrentUserRepair then
    Result := EnsurePawnIO;
end;

procedure CurStepChanged(CurStep: TSetupStep);
var
  OwnerSid, TaskName, Failure, CachePath: String;
  MetadataPrepared, MetadataRolledBack: Boolean;
begin
  if CurStep <> ssPostInstall then
    Exit;
  PostInstallFailed := True;
  MetadataPrepared := True;
  CachePath := ExpandConstant('{app}\installer\LCDSirPlus-Setup.exe');
  if not ForceDirectories(ExtractFileDir(CachePath)) then
    MetadataPrepared := False;
  if not SourceIsCache and
      not CopyFileAtomic(ExpandConstant('{srcexe}'), CachePath) then
    MetadataPrepared := False;
  if not FileExists(CachePath) then
    MetadataPrepared := False;
  if MetadataPrepared and not PreserveMachineStartup and not WriteOwnerMetadata(CurrentUserSid,
      CurrentTaskName) then
    MetadataPrepared := False;

  if not MetadataPrepared then begin
    MetadataRolledBack := RollbackPreparedMetadata;
    if MetadataRolledBack then
      RaiseException('Setup could not prepare the files needed to repair or uninstall LCDSirPlus. The previous maintenance files were restored. Retry setup.')
    else
      RaiseException('Setup could not prepare the files needed to repair or uninstall LCDSirPlus, and could not restore the previous maintenance files. Personal LCDSirPlus settings were not touched. Close setup and retry.');
  end;

  if PreserveMachineStartup then begin
    PostInstallFailed := False;
    Exit;
  end;

  if WizardIsTaskSelected('startup') and not TrustedMachineInstallFolder(ExpandConstant('{app}')) then begin
    MetadataPrepared := False;
    Failure := 'the installed executable or its directory does not have protected ownership and permissions';
  end
  else if WizardIsTaskSelected('startup') then
    MetadataPrepared := RunTaskMutation('create', CurrentUserSid,
      CurrentTaskName, False, OwnerSid, TaskName, Failure)
  else
    MetadataPrepared := RunTaskMutation('setup-delete', CurrentUserSid,
      CurrentTaskName, False, OwnerSid, TaskName, Failure);
  if not MetadataPrepared then begin
    MetadataRolledBack := RollbackPreparedMetadata;
    if MetadataRolledBack then
      RaiseException('Setup could not update the ''LCDSirPlus startup task'' in Task Scheduler > Task Scheduler Library: ' + Failure +
        '. Maintenance rollback finished. If task restoration was uncertain, its owner record was kept for later cleanup. Personal LCDSirPlus settings were not touched. Retry setup.')
    else
      RaiseException('Setup could not update the ''LCDSirPlus startup task'' in Task Scheduler > Task Scheduler Library: ' + Failure +
        '. Setup could not restore all previous task or maintenance data. Personal LCDSirPlus settings were not touched. Close setup and retry.');
  end;
  { Keep the named task recoverable until Task Scheduler confirms deletion. }
  if not WizardIsTaskSelected('startup') and
      not WriteOwnerMetadata(CurrentUserSid, '') then begin
    RaiseException('Setup removed the LCDSirPlus startup task but could not finish updating the uninstall details. Retry setup.');
  end;
  PostInstallFailed := False;
end;

function GetCustomSetupExitCode: Integer;
begin
  Result := 0;
  if PostInstallFailed then
    Result := 10;
end;

function InitializeUninstall: Boolean;
var
  OwnerSid, TaskName, Failure: String;
  HasMetadata, HasOwner: Boolean;
begin
  PreviousInstallDir := '';
  UninstallTaskSid := '';
  UninstallTaskName := '';
  LegacyCurrentUserRepair := not IsAdminInstallMode;
  if LegacyCurrentUserRepair then begin
    if IsAdmin or not ReadRegisteredInstallDir(HKCU64, PreviousInstallDir) or
        (CompareText(RemoveBackslashUnlessRoot(ExpandFileName(PreviousInstallDir)),
          RemoveBackslashUnlessRoot(ExpandFileName(ExpandConstant('{app}')))) <> 0) or
        not ReadSetupOwnerSid(CurrentUserSid) or
        not TrustedCurrentUserInstallFolder(ExpandConstant('{app}'), CurrentUserSid) then begin
      SuppressibleMsgBox('LCDSirPlus could not verify the registered current-user installation folder. The startup task and installed files were left unchanged.',
        mbError, MB_OK, IDOK);
      Result := False;
      Exit;
    end;
  end
  else if not TrustedMachineInstallFolder(ExpandConstant('{app}')) then begin
    SuppressibleMsgBox('LCDSirPlus could not verify the all-users installation folder. The startup task and installed files were left unchanged.',
      mbError, MB_OK, IDOK);
    Result := False;
    Exit;
  end;
  HasMetadata := ReadOwnerMetadata(ExpandConstant('{app}'), UninstallTaskSid, UninstallTaskName);
  HasOwner := ReadOwnerBinding(ScopeRoot, ExpandConstant('{app}'), OwnerSid);
  if HasOwner and not HasMetadata then begin
    UninstallTaskSid := OwnerSid;
    UninstallTaskName := '{#StartupTaskName}';
  end
  else if not HasMetadata or
      (HasOwner and (CompareText(UninstallTaskSid, OwnerSid) <> 0)) then begin
    SuppressibleMsgBox('LCDSirPlus uninstall could not verify whether it created the ''LCDSirPlus startup task'' in Task Scheduler > Task Scheduler Library. The startup task, installed files, and personal settings were left unchanged. From the original Windows account, repair this installation with verified LCDSirPlus Setup and then retry uninstall. See the recovery section of the instruction manual.',
      mbError, MB_OK, IDOK);
    Result := False;
    Exit;
  end;
  if UninstallTaskName = '' then begin
    Result := True;
    Exit;
  end;
  Result := RunTaskMutation('validate-uninstall', UninstallTaskSid,
    UninstallTaskName, False, OwnerSid, TaskName, Failure);
  if not Result then
    SuppressibleMsgBox('LCDSirPlus uninstall could not verify the ''LCDSirPlus startup task'' in Task Scheduler > Task Scheduler Library: ' +
      Failure + '. The task, installed files, and personal settings were left unchanged. Do not delete the task unless you have verified that it belongs to LCDSirPlus. Correct the Windows error, then retry uninstall from Settings > Apps > Installed apps.',
      mbError, MB_OK, IDOK);
end;

procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  OwnerSid, TaskName, Failure: String;
begin
  if (CurUninstallStep <> usUninstall) or (UninstallTaskName = '') then
    Exit;
  if not RunTaskMutation('uninstall-delete', UninstallTaskSid,
      UninstallTaskName, False, OwnerSid, TaskName, Failure) then
    RaiseException('LCDSirPlus uninstall could not remove the verified ''LCDSirPlus startup task'' from Task Scheduler > Task Scheduler Library: ' +
      Failure + '. Application files and personal settings were left unchanged. Correct the Windows error, then retry uninstall from Settings > Apps > Installed apps.');
end;
