# OWNER-RUN ONLY (NOTIFICATION_ACCESS.md). Removes the current-user Awl.Rust.Dev
# package registration. Files in the identity folder are left in place.
$ErrorActionPreference = 'Stop'
foreach ($p in @(Get-AppxPackage -Name 'Awl.Rust.Dev' | Where-Object { $_.Name -ceq 'Awl.Rust.Dev' })) {
    Remove-AppxPackage -Package $p.PackageFullName -ErrorAction Stop
}
Write-Output ('identity_absent=' + (@(Get-AppxPackage -Name 'Awl.Rust.Dev').Count -eq 0).ToString().ToLowerInvariant())
