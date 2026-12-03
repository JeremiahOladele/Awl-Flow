# OWNER-RUN ONLY (NOTIFICATION_ACCESS.md). Replaces the exe in the identity app
# folder with a newer release. Registration and Windows consent are kept.
param(
    [Parameter(Mandatory = $true)][string]$Binary
)
$ErrorActionPreference = 'Stop'
$app = Join-Path $env:LOCALAPPDATA 'Awl-Rust-Dev\identity\app'
$target = Join-Path $app 'Awl-Rust-Dev.exe'
$Binary = (Resolve-Path -LiteralPath $Binary).Path
# A plain build or a versioned release (releases/Awl-Rust-Dev-<version>.exe, docs/VERSIONING.md);
# either is copied in as Awl-Rust-Dev.exe, the name the package identity expects.
if ((Split-Path -Leaf $Binary) -cnotmatch '^Awl-Rust-Dev(-\d+\.\d+\.\d+)?\.exe$') { throw 'Binary must be Awl-Rust-Dev.exe or Awl-Rust-Dev-<version>.exe' }
if (-not (Test-Path -LiteralPath $target -PathType Leaf)) { throw 'Identity app folder missing; run Register-Identity.ps1 first.' }
$running = @(Get-Process -Name 'Awl-Rust-Dev' -ErrorAction SilentlyContinue | Where-Object { $_.Path -ieq $target })
if ($running.Count -ne 0) { throw 'Awl is running from the identity folder; quit it first.' }
Copy-Item -LiteralPath $Binary -Destination $target -Force
Write-Output ('identity_binary_updated=' + ((Get-FileHash -LiteralPath $target).Hash -eq (Get-FileHash -LiteralPath $Binary).Hash).ToString().ToLowerInvariant())
