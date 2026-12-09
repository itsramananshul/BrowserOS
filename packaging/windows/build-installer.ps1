# Builds RooSetup-<version>.exe from the portable Roo folder.
#
#   .\build-installer.ps1
#   .\build-installer.ps1 -PackageDir D:\Roo
#
# Inno Setup 6 is required. The winget package installs it per user at
# %LOCALAPPDATA%\Programs\Inno Setup 6; a system-wide install is also found.

param(
  [string]$PackageDir = 'C:\Users\akans\Roo',
  [string]$Iscc = ''
)

$ErrorActionPreference = 'Stop'

if (-not $Iscc) {
  $candidates = @(
    (Join-Path $env:LOCALAPPDATA 'Programs\Inno Setup 6\ISCC.exe'),
    'C:\Program Files (x86)\Inno Setup 6\ISCC.exe',
    'C:\Program Files\Inno Setup 6\ISCC.exe'
  )
  $Iscc = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1
}

if (-not $Iscc) {
  throw 'ISCC.exe not found. Install Inno Setup 6: winget install JRSoftware.InnoSetup'
}
if (-not (Test-Path (Join-Path $PackageDir 'Roo.vbs'))) {
  throw "Package folder not found or incomplete: $PackageDir"
}

Write-Host "Package: $PackageDir"
Write-Host "Compiler: $Iscc"

& $Iscc "/DPackageDir=$PackageDir" (Join-Path $PSScriptRoot 'roo.iss')
if ($LASTEXITCODE -ne 0) {
  throw "ISCC failed with exit code $LASTEXITCODE"
}

Get-ChildItem (Join-Path $PSScriptRoot 'output') |
  Select-Object Name, @{Name = 'SizeMB'; Expression = { [math]::Round($_.Length / 1MB, 1) } }, LastWriteTime |
  Format-Table -AutoSize
