#define Original "VVRemote-Windows-" + SuiteVersion + "-win-x64.exe"
[Setup]
AppName=VV远程
AppVersion={#SuiteVersion}
AppPublisher=VVRemote
AppPublisherURL=https://github.com/ATIpiu/PiuLink-Community
OutputBaseFilename=VVRemote-Windows-{#SuiteVersion}-win-x64-compact
SetupIconFile=..\..\windows-host\rust-host\assets\vv-remote.ico
PrivilegesRequired=lowest
ArchitecturesAllowed=x64compatible
MinVersion=10.0
CreateAppDir=no
Uninstallable=no
DisableProgramGroupPage=yes
DisableWelcomePage=yes
DisableReadyPage=yes
UsePreviousLanguage=no
ArchiveExtraction=enhanced/nopassword
WizardStyle=modern

[Files]
Source: "{#Archive}"; DestDir: "{tmp}"; DestName: "media.7z"; Flags: nocompression ignoreversion

[Run]
Filename: "{localappdata}\VVRemote\Installers\{#Original}"; Description: "Open VV远程 Setup"; Flags: postinstall nowait skipifsilent

[Code]
procedure CurStepChanged(Step: TSetupStep);
var
  Media, Bundle: String;
  Code: Integer;
begin
  if Step <> ssPostInstall then Exit;
  Media := ExpandConstant('{tmp}\media');
  Bundle := ExpandConstant('{localappdata}\VVRemote\Installers\{#Original}');
  WizardForm.StatusLabel.Caption := 'Unpacking VV远程...';
  ForceDirectories(Media);
  ExtractArchive(ExpandConstant('{tmp}\media.7z'), Media, '', True, nil);
  WizardForm.StatusLabel.Caption := 'Preparing the verified VV远程 installer...';
  if not Exec(Media + '\RestoreBundle.exe', AddQuotes(Bundle), Media, SW_HIDE, ewWaitUntilTerminated, Code) or (Code <> 0) then
    RaiseException('Could not restore and verify the installer. The full EXE is available on the download page.');
end;
