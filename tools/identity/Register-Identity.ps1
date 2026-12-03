# OWNER-RUN ONLY (NOTIFICATION_ACCESS.md, AWL_FLOW_RENAME.md). Registers Awl
# Flow's sparse package identity for the current user. No signing, certificate,
# elevation or policy change. Awl Flow has the identity only when started from
# the app folder.
param(
    [Parameter(Mandatory = $true)][string]$Binary
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$source = Join-Path $root 'packaging\identity'
$base = Join-Path $env:LOCALAPPDATA 'Awl-Flow\identity'
$package = Join-Path $base 'package'
$app = Join-Path $base 'app'
$Binary = (Resolve-Path -LiteralPath $Binary).Path
# A plain build or a versioned release (releases/Awl-Flow-<version>.exe, docs/VERSIONING.md);
# either is copied in as Awl-Flow.exe, the name the package identity expects.
if ((Split-Path -Leaf $Binary) -cnotmatch '^Awl-Flow(-\d+\.\d+\.\d+)?\.exe$') { throw 'Binary must be Awl-Flow.exe or Awl-Flow-<version>.exe' }
if (@(Get-AppxPackage -Name 'Awl.Flow').Count -ne 0) {
    throw 'Awl.Flow is already registered. Use Update-IdentityBinary.ps1, or Unregister-Identity.ps1 first.'
}
New-Item -ItemType Directory -Force -Path (Join-Path $package 'Assets'), (Join-Path $app 'Assets') | Out-Null
Copy-Item -LiteralPath (Join-Path $source 'AppxManifest.xml') -Destination $package -Force
Copy-Item -Path (Join-Path $source 'Assets\*.png') -Destination (Join-Path $package 'Assets') -Force
Copy-Item -Path (Join-Path $source 'Assets\*.png') -Destination (Join-Path $app 'Assets') -Force
Copy-Item -LiteralPath $Binary -Destination (Join-Path $app 'Awl-Flow.exe') -Force
Add-AppxPackage -Register (Join-Path $package 'AppxManifest.xml') -ExternalLocation $app -ErrorAction Stop
Write-Output ('identity_registered=' + (@(Get-AppxPackage -Name 'Awl.Flow').Count -eq 1).ToString().ToLowerInvariant())
Write-Output ('start_with_identity=' + (Join-Path $app 'Awl-Flow.exe'))
