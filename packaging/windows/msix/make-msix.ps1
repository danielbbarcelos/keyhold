# Builds Keyhold.msix from the programs in target\release. Run from the repository root.
#
#   packaging\windows\msix\make-msix.ps1 -Version 1.3.0 -Out dist\Keyhold.msix
#
# The identity defaults are placeholders for a test build; the Store build passes the three values
# Partner Center shows on the app's "Product identity" page. -Pfx signs the package for installing
# outside the Store (a test); the Store signs what it publishes, so the Store build is not signed.
param(
  [Parameter(Mandatory)] [string] $Version,
  [string] $Name = 'Keyhold.Test',
  [string] $Publisher = 'CN=Keyhold Test',
  [string] $PublisherDisplayName = 'Keyhold',
  [string] $Out = 'dist\Keyhold.msix',
  [string] $Pfx = '',
  [string] $PfxPassword = ''
)
$ErrorActionPreference = 'Stop'

# The Store wants four numbers, the last one 0.
if ($Version -notmatch '^\d+\.\d+\.\d+$') { throw "version $Version is not X.Y.Z" }
$packageVersion = "$Version.0"

$here = $PSScriptRoot
$stage = Join-Path ([IO.Path]::GetTempPath()) "keyhold-msix-$([Guid]::NewGuid())"
New-Item -ItemType Directory -Path "$stage\Assets" | Out-Null

try {
  foreach ($exe in 'keyhold.exe', 'keyhold-launch.exe') {
    Copy-Item "target\release\$exe" $stage
  }
  Copy-Item "$here\Assets\*.png" "$stage\Assets"

  $manifest = Get-Content "$here\AppxManifest.xml" -Raw
  $manifest = $manifest.Replace('@NAME@', [Security.SecurityElement]::Escape($Name))
  $manifest = $manifest.Replace('@PUBLISHER_DISPLAY_NAME@', [Security.SecurityElement]::Escape($PublisherDisplayName))
  $manifest = $manifest.Replace('@PUBLISHER@', [Security.SecurityElement]::Escape($Publisher))
  $manifest = $manifest.Replace('@VERSION@', $packageVersion)
  if ($manifest -match '@[A-Z_]+@') { throw "a placeholder was left in the manifest: $($Matches[0])" }
  [IO.File]::WriteAllText("$stage\AppxManifest.xml", $manifest, [Text.UTF8Encoding]::new($false))

  # The newest Windows SDK on the machine.
  $sdk = Get-ChildItem "${env:ProgramFiles(x86)}\Windows Kits\10\bin\10.*\x64\makeappx.exe" |
    Sort-Object { [version]$_.Directory.Parent.Name } | Select-Object -Last 1
  if (-not $sdk) { throw 'makeappx.exe not found: install the Windows SDK' }

  New-Item -ItemType Directory -Force -Path (Split-Path $Out) | Out-Null
  & $sdk.FullName pack /o /d $stage /p $Out
  if ($LASTEXITCODE -ne 0) { throw 'makeappx failed' }

  if ($Pfx) {
    $signtool = Join-Path $sdk.DirectoryName 'signtool.exe'
    & $signtool sign /fd SHA256 /f $Pfx /p $PfxPassword $Out
    if ($LASTEXITCODE -ne 0) { throw 'signtool failed' }
  }

  "${Out}: $Name $packageVersion, $Publisher"
}
finally {
  Remove-Item -Recurse -Force $stage
}
