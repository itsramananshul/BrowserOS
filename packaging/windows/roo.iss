; Roo installer for Windows.
;
; Builds a per-user installer from the portable Roo folder. The installer does
; not need administrator rights: it writes to %LOCALAPPDATA%\Programs\Roo and
; leaves user state in %LOCALAPPDATA%\Roo, where the launcher already keeps it.
;
; Compile with build-installer.ps1. Override the source folder with
; /DPackageDir=C:\path\to\Roo if the package lives somewhere else.

#ifndef PackageDir
  #define PackageDir "C:\Users\akans\Roo"
#endif

#define AppName "Roo"
#define AppVersion "0.0.169"
#define AppPublisher "Anshul Raman"
#define AppURL "https://github.com/itsramananshul/Roo"

[Setup]
AppId={{6C1D0F5E-8A3B-4E7A-9D2F-3B7C1A5E9F42}
AppName={#AppName}
AppVersion={#AppVersion}
AppVerName={#AppName} {#AppVersion}
AppPublisher={#AppPublisher}
AppPublisherURL={#AppURL}
AppSupportURL={#AppURL}
AppUpdatesURL={#AppURL}
DefaultDirName={localappdata}\Programs\Roo
DefaultGroupName=Roo
DisableProgramGroupPage=yes
PrivilegesRequired=lowest
PrivilegesRequiredOverridesAllowed=dialog
LicenseFile={#PackageDir}\LICENSE
OutputDir=output
OutputBaseFilename=RooSetup-{#AppVersion}
SetupIconFile={#PackageDir}\roo.ico
UninstallDisplayIcon={app}\roo.ico
Compression=lzma2/max
SolidCompression=yes
WizardStyle=modern
ArchitecturesAllowed=x64compatible
ArchitecturesInstallIn64BitMode=x64compatible
MinVersion=10.0
CloseApplications=yes
RestartApplications=no
VersionInfoVersion={#AppVersion}.0
VersionInfoCompany={#AppPublisher}
VersionInfoDescription={#AppName} installer
VersionInfoProductName={#AppName}

[Languages]
Name: "english"; MessagesFile: "compiler:Default.isl"

[Tasks]
Name: "desktopicon"; Description: "Create a desktop shortcut"; GroupDescription: "Shortcuts:"

[Files]
; The whole portable package: browser, extension, server, launcher, docs.
; The empty data\ folder and any logs belong to a local run, not to the app.
; *.roo-original / *.roo-prev / *.roo-branded1 / *.orig2 / *.browseros-original
; are backups left by the rebranding step; they are not part of the product.
Source: "{#PackageDir}\*"; DestDir: "{app}"; Flags: ignoreversion recursesubdirs createallsubdirs; Excludes: "data\*,*.log,*.roo-original,*.roo-prev,*.roo-branded1,*.orig2,*.browseros-original"

[Icons]
Name: "{autoprograms}\Roo"; Filename: "{app}\Roo.vbs"; WorkingDir: "{app}"; IconFilename: "{app}\roo.ico"
Name: "{autodesktop}\Roo"; Filename: "{app}\Roo.vbs"; WorkingDir: "{app}"; IconFilename: "{app}\roo.ico"; Tasks: desktopicon

[Run]
Filename: "{app}\Roo.vbs"; Description: "Launch Roo"; Flags: shellexec nowait postinstall skipifsilent

[Code]
procedure CurUninstallStepChanged(CurUninstallStep: TUninstallStep);
var
  DataDir: String;
begin
  if CurUninstallStep = usUninstall then
  begin
    DataDir := ExpandConstant('{localappdata}\Roo');
    if DirExists(DataDir) and (not UninstallSilent) then
    begin
      if MsgBox('Also delete your Roo data?' + #13#10#13#10 +
                'This removes the browser profile, history, conversations, provider settings and memory stored in ' + DataDir + '.' + #13#10#13#10 +
                'Choose No to keep them for a later install.',
                mbConfirmation, MB_YESNO or MB_DEFBUTTON2) = IDYES then
      begin
        DelTree(DataDir, True, True, True);
      end;
    end;
  end;
end;
