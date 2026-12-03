# OWNER-RUN ONLY (NOTIFICATION_ACCESS.md). Removes a current-user package
# registration: Awl.Flow by default, or the pre-0.8.0 one with
# -Name Awl.Rust.Dev (AWL_FLOW_RENAME.md). Files in the identity folder are
# left in place.
param(
    [ValidateSet('Awl.Flow', 'Awl.Rust.Dev')][string]$Name = 'Awl.Flow'
)
$ErrorActionPreference = 'Stop'
foreach ($p in @(Get-AppxPackage -Name $Name | Where-Object { $_.Name -ceq $Name })) {
    Remove-AppxPackage -Package $p.PackageFullName -ErrorAction Stop
}
Write-Output ('identity_absent=' + (@(Get-AppxPackage -Name $Name).Count -eq 0).ToString().ToLowerInvariant())
