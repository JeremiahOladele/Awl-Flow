# OWNER-RUN ONLY (NOTIFICATION_ACCESS.md). Replaces the exe in the identity app
# folder with a newer release. Registration and Windows consent are kept.
param(
    [Parameter(Mandatory = $true)][string]$Binary
)
$ErrorActionPreference = 'Stop'
$app = Join-Path $env:LOCALAPPDATA 'Awl-Flow\identity\app'
$target = Join-Path $app 'Awl-Flow.exe'
$Binary = (Resolve-Path -LiteralPath $Binary).Path
# A plain build or a versioned release (releases/Awl-Flow-<version>.exe, docs/VERSIONING.md);
# either is copied in as Awl-Flow.exe, the name the package identity expects.
if ((Split-Path -Leaf $Binary) -cnotmatch '^Awl-Flow(-\d+\.\d+\.\d+)?\.exe$') { throw 'Binary must be Awl-Flow.exe or Awl-Flow-<version>.exe' }
if (-not (Test-Path -LiteralPath $target -PathType Leaf)) { throw 'Identity app folder missing; run Register-Identity.ps1 first.' }
$running = @(Get-Process -Name 'Awl-Flow' -ErrorAction SilentlyContinue | Where-Object { $_.Path -ieq $target })
if ($running.Count -ne 0) { throw 'Awl Flow is running from the identity folder; quit it first.' }
Copy-Item -LiteralPath $Binary -Destination $target -Force
Write-Output ('identity_binary_updated=' + ((Get-FileHash -LiteralPath $target).Hash -eq (Get-FileHash -LiteralPath $Binary).Hash).ToString().ToLowerInvariant())
