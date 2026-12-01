# Awl-Identity-Spike: review-only artifact packet — 2026-11-30

Prepared, NOT built or run. No Windows API Cargo features enabled, no registration/access/trust/certificate/Developer Mode/elevation changes. The only generated .msix is a local unsigned metadata-only SDK lint artifact, NOT an installer or deployment proposal. The spike crate is physically outside the product checkout at C:\Users\jerem\Desktop\Awl-Identity-Spike and has its own [workspace]. Product Cargo manifests/lock/dependencies were hash-checked unchanged. No Cargo command was run. No spike Cargo.lock exists yet.

## Exact features awaiting owner approval

Pinned dependency: windows = "=0.62.2", optional=true, default-features=false. Its active feature list is ABSENT. The crate gate spike-api is defined but disabled and main.rs fails closed without it. After explicit owner approval, add only the following Windows features to this isolated dependency, then build with the spike-api gate:

```text
std
ApplicationModel
Foundation
UI_Notifications_Management
Win32_Foundation
Win32_Storage_Packaging_Appx
Win32_System_WinRT
Win32_System_Threading
Win32_UI_WindowsAndMessaging
```

Reasons: std enables async .when support in the pinned projection; ApplicationModel checks package name/publisher/full/family identity; Foundation supports required WinRT types; notification management covers request/status/count; Appx provides native package/AUMID checks; WinRT initializes the STA; Threading and WindowsAndMessaging provide an event-driven native thread queue and one-shot deadline. Foundation Win32 supplies result/message types. No window is created, no UI toolkit or renderer is linked.

The pinned crate implies these seven parent features: UI, UI_Notifications, Win32, Win32_Storage, Win32_Storage_Packaging, Win32_System, Win32_UI. std also enables std support in its existing transitive projection crates. No extra direct dependency and no radio/hotspot/device-setting API feature is proposed. Before approval, do not use --all-features, --features spike-api, cargo check/build or an IDE build. Source was rustfmt-parsed, not Windows-type-checked or linked.

## Actual package manifest contents

```xml
<?xml version="1.0" encoding="UTF-8"?>
<Package xmlns="http://schemas.microsoft.com/appx/manifest/foundation/windows10"
 xmlns:uap="http://schemas.microsoft.com/appx/manifest/uap/windows10"
 xmlns:uap3="http://schemas.microsoft.com/appx/manifest/uap/windows10/3"
 xmlns:uap10="http://schemas.microsoft.com/appx/manifest/uap/windows10/10"
 xmlns:rescap="http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities"
 IgnorableNamespaces="uap uap3 uap10 rescap">
  <Identity Name="Awl.Rust.Dev.NotificationSpike" Publisher="CN=Awl-Rust-Dev" Version="0.0.1.0" ProcessorArchitecture="neutral" />
  <Properties>
    <DisplayName>Awl Identity Spike</DisplayName>
    <PublisherDisplayName>Awl-Rust-Dev</PublisherDisplayName>
    <Logo>Assets\StoreLogo.png</Logo>
    <uap10:AllowExternalContent>true</uap10:AllowExternalContent>
  </Properties>
  <Resources><Resource Language="en-us" /></Resources>
  <Dependencies><TargetDeviceFamily Name="Windows.Desktop" MinVersion="10.0.19041.0" MaxVersionTested="10.0.26300.0" /></Dependencies>
  <Applications>
    <Application Id="AwlIdentitySpike" Executable="Awl-Identity-Spike.exe" uap10:TrustLevel="mediumIL" uap10:RuntimeBehavior="win32App">
      <uap:VisualElements AppListEntry="none" DisplayName="Awl Identity Spike" Description="Review-only native identity and bounded notification count spike" BackgroundColor="transparent" Square150x150Logo="Assets\Square150x150Logo.png" Square44x44Logo="Assets\Square44x44Logo.png" />
    </Application>
  </Applications>
  <Capabilities>
    <uap3:Capability Name="userNotificationListener" />
    <rescap:Capability Name="runFullTrust" />
    <rescap:Capability Name="unvirtualizedResources" />
  </Capabilities>
</Package>
```

## Actual embedded Win32 manifest contents

```xml
<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<assembly xmlns="urn:schemas-microsoft-com:asm.v1" manifestVersion="1.0">
  <assemblyIdentity version="0.0.1.0" processorArchitecture="amd64" name="Awl.Identity.Spike" type="win32" />
  <trustInfo xmlns="urn:schemas-microsoft-com:asm.v3"><security><requestedPrivileges><requestedExecutionLevel level="asInvoker" uiAccess="false" /></requestedPrivileges></security></trustInfo>
  <msix xmlns="urn:schemas-microsoft-com:msix.v1" packageName="Awl.Rust.Dev.NotificationSpike" publisher="CN=Awl-Rust-Dev" applicationId="AwlIdentitySpike" />
  <compatibility xmlns="urn:schemas-microsoft-com:compatibility.v1"><application><supportedOS Id="{8e0f7a12-bfb3-4fe8-b9a5-48fd50a15a9a}" /></application></compatibility>
</assembly>
```

The name Awl.Rust.Dev.NotificationSpike, publisher CN=Awl-Rust-Dev and application ID AwlIdentitySpike match exactly between these files. Executable is Awl-Identity-Spike.exe. uap3 is http://schemas.microsoft.com/appx/manifest/uap/windows10/3; rescap is http://schemas.microsoft.com/appx/manifest/foundation/windows10/restrictedcapabilities. Package has exactly notification-listener/full-trust/unvirtualized-resources capabilities. Full trust means a normal medium-IL Win32 process, not elevation. No cellular/radio capability is declared.

## Validation performed

- XML parsed with DTD/external resolution prohibited; exact names, namespaces, process model, capabilities and identity pairs checked.
- SDK 10.0.28000.0 mt.exe -validate_manifest passed for the embedded manifest.
- SDK MakeAppx pack /nv accepted the metadata manifest. /nv skips installability/file and additional semantic checks, so this is parse/schema sanity, NOT registration proof or full schema/deployment certification. The standalone SDK XSD import graph has missing namespace dependencies; no full .NET XmlSchemaSet validation is claimed.
- All three PowerShell scripts parsed; generated PNGs are RGBA and correct dimensions (50,44,150), synthetic geometric artwork only. Rustfmt parsing/check passed. Optional Windows dependency remains featureless, gated off, and no Cargo build/metadata run occurred.
- No actual ACL baseline was captured yet: do it after the final exe is built/prepared and immediately before registration, so the file set is stable.
- Package identity/consent/native UI-thread/count/timeout/cancellation runtime behavior remains UNTESTED. No success example below is a measured result.

## Exact owner command blocks and expected output

These are proposals for review, NOT permission for the agent to run them. Registration and notification access remain owner-run after separate approval. A Windows-owned permission prompt may appear in the count step; the spike has no custom UI, HWND or product shell. Do not substitute PowerShell's process identity for the spike's.

### A. Review/lint now; no features, build or registration

```powershell
Set-Location -LiteralPath 'C:\Users\jerem\Desktop\Awl-Identity-Spike'
& '.\scripts\Validate-Review.ps1'
```

Expected booleans: xml_well_formed=true, identity_fields_match=true, capability_namespaces_valid=true, capability_set_exact=true, embedded_manifest_sdk_valid=true, package_manifest_sdk_sanity=true, installability_validated=false, powershell_syntax_valid=true, registration_executed=false, spike_executed=false.

### B. Build ONLY after approval of the exact feature set above

The agent must first update the isolated optional dependency to the approved feature list. The script refuses the current unconfigured feature list even with the acknowledgment flag. It never edits Cargo.toml, runs the exe, registers a package or signs anything.

```powershell
Set-Location -LiteralPath 'C:\Users\jerem\Desktop\Awl-Identity-Spike'
& '.\scripts\Build-Spike.ps1' -FeaturesApproved
```

Expected after approval/configuration: build_succeeded=true, spike_executable_prepared=true. Without the acknowledgment flag: feature_approval_required=true, exit2. Without the reviewed Cargo feature list: build_succeeded=false, exit1. Offline x64 build output is copied once to external\Awl-Identity-Spike.exe; no overwrite. Normal build/type/link errors must be fixed and re-reviewed before moving on; none have been tested yet.

### C. Standalone baseline before any registration

```powershell
& 'C:\Users\jerem\Desktop\Awl-Identity-Spike\external\Awl-Identity-Spike.exe' --identity-only
```

Expected: executable-name/arguments/apartment true; identity_present=false, identity_matches_expected=false; every access/read flag false, count0, contents_materialized=false, spike_refs_released=true, timed_out=false, spike_succeeded=true, exit0. Here succeeded means identity query worked, not that identity exists.

### D. Save ACL baseline, then register only after exact-command approval

```powershell
Set-Location -LiteralPath 'C:\Users\jerem\Desktop\Awl-Identity-Spike'
$ErrorActionPreference = 'Stop'
if (-not (Test-Path -LiteralPath '.\external\Awl-Identity-Spike.exe' -PathType Leaf)) { throw 'Reviewed spike executable missing' }
& '.\scripts\Compare-ExternalAcl.ps1' -Phase Before
if ($LASTEXITCODE -ne 0) { throw 'ACL baseline failed; stop' }
if (@(Get-AppxPackage -Name 'Awl.Rust.Dev.NotificationSpike').Count -ne 0) { throw 'Spike identity already registered; stop' }
Add-AppxPackage -Register 'C:\Users\jerem\Desktop\Awl-Identity-Spike\identity\AppxManifest.xml' -ExternalLocation 'C:\Users\jerem\Desktop\Awl-Identity-Spike\external' -ErrorAction Stop
Write-Output ('spike_registered=' + (@(Get-AppxPackage -Name 'Awl.Rust.Dev.NotificationSpike').Count -eq 1).ToString().ToLowerInvariant())
& '.\scripts\Compare-ExternalAcl.ps1' -Phase After
```

Expected: acl_snapshot_succeeded=true, acl_before_saved=true; spike_registered=true; acl_snapshot_succeeded=true, acl_after_saved=true and acl_equal=true OR false according to the actual DACL result. A difference is reported, not hidden/restored automatically; review it before proceeding. ACL files contain test paths/SIDs as required by icacls /save, remain local under review, and contain no notifications. Script rejects links and existing snapshots; no /grant, /reset or /restore. Registration failure stops work; no elevated/signed/AllowUnsigned/policy fallback. OS deployment errors can contain package/path metadata; do not export raw deployment logs as spike output.

### E. Confirm direct identity, then owner-initiated permission/count

```powershell
$spikeIdentityOutput = & 'C:\Users\jerem\Desktop\Awl-Identity-Spike\external\Awl-Identity-Spike.exe' --identity-only
$spikeIdentityOutput
if ($LASTEXITCODE -ne 0 -or $spikeIdentityOutput -notcontains 'identity_present=true' -or $spikeIdentityOutput -notcontains 'identity_matches_expected=true') { throw 'Identity gate failed; stop' }
& 'C:\Users\jerem\Desktop\Awl-Identity-Spike\external\Awl-Identity-Spike.exe' --request-and-count --limit 32 --timeout-seconds 60
```

First require identity_present=true, identity_matches_expected=true and spike_succeeded=true. Do NOT run the count command if identity verification fails. The count command requests consent on the main STA/message-pumped native thread; whether Windows accepts this context without a visible app window is the actual spike question, not assumed solved. If rejected, stop/report; do not add a framework/window workaround.

Allowed/read-success output example below is illustrative. Count can be0..32; truncation reflects whether the OS Size exceeds32:

```text
spike_executable_name_valid=true
arguments_valid=true
apartment_initialized=true
identity_present=true
identity_matches_expected=true
access_requested=true
access_allowed=true
access_denied=false
access_unspecified=false
access_revoked=false
read_succeeded=true
notification_count_capped=0
notification_count_truncated=false
contents_materialized=false
spike_refs_released=true
timed_out=false
spike_succeeded=true
```

Denied: access_denied=true, access_allowed=false, read_succeeded=false, spike_succeeded=false, exit1. Dismissed/unspecified is separate. API failure or timeout also exits1; timeout sets timed_out=true. Panic uses only spike_panicked=true and exit2. No exception messages, identities, sender, IDs, text, images, timestamps, notifications files or network transmission. Zero notifications is valid success. UserNotificationListener.GetNotificationsAsync has no count limit: this tool obtains Size only and reports min(Size,32); it cannot bound Windows' internal snapshot allocation. Returned views/operations/listener are released before the report is printed. A failed/denied/unspecified spike is NOT a passed read gate.

### F. Rollback: remove only the current-user spike identity

Finish the spike first. No AllUsers/force shutdown/certificates/data deletion are involved.

```powershell
Set-Location -LiteralPath 'C:\Users\jerem\Desktop\Awl-Identity-Spike'
$ErrorActionPreference = 'Stop'
$spikePackages = @(Get-AppxPackage -Name 'Awl.Rust.Dev.NotificationSpike' | Where-Object { $_.Name -ceq 'Awl.Rust.Dev.NotificationSpike' })
foreach ($spikePackage in $spikePackages) { Remove-AppxPackage -Package $spikePackage.PackageFullName -ErrorAction Stop }
Write-Output ('spike_absent=' + (@(Get-AppxPackage -Name 'Awl.Rust.Dev.NotificationSpike').Count -eq 0).ToString().ToLowerInvariant())
& '.\scripts\Compare-ExternalAcl.ps1' -Phase Rollback
& '.\external\Awl-Identity-Spike.exe' --identity-only
```

Expected spike_absent=true; ACL snapshot/rollback_saved=true and acl_equal according to the actual DACL comparison; final identity_present=false with successful standalone identity-only query. Unregistering is not a promise to erase Windows consent history or restore DACLs. No automatic restore or recursive deletion; artifacts stay local for inspection. No product/WPF identity, release exe or data folder is touched.

## Current stop and later work

Stop after artifacts are prepared for review. Ask the owner before enabling the nine Windows features/building. No registration/access request regardless of feature approval; those are separate owner-run steps. All runtime spike gates remain unproven.

Panel/settings work may proceed independently in a later turn while the spike is pending; Notifications must show access not enabled. Real feed remains a later checkpoint after the spike passes. First settings checkpoint now attempts inline Wi-Fi/Bluetooth via permission-aware Radio.RequestAccessAsync/SetStateAsync, confirmed by StateChanged, with explicit Settings fallback. No automated test may ever change a real radio, hotspot, airplane mode or ANY device setting: fake backends only; actual changes owner-run. Full native HWND/geometry/surface/matrix/idle/legacy/new-release gates remain unchanged.

No product code changed, no release built; earlier release commands/directories remain intact. External source files are outside product Git; preserve/share this review folder explicitly if committing documentation.

## Files prepared/changed

External crate sources and assets (outside product Git):

- C:/Users/jerem/Desktop/Awl-Identity-Spike/Cargo.toml
- C:/Users/jerem/Desktop/Awl-Identity-Spike/build.rs
- C:/Users/jerem/Desktop/Awl-Identity-Spike/src/main.rs
- C:/Users/jerem/Desktop/Awl-Identity-Spike/src/probe.rs
- C:/Users/jerem/Desktop/Awl-Identity-Spike/Awl-Identity-Spike.manifest
- C:/Users/jerem/Desktop/Awl-Identity-Spike/identity/AppxManifest.xml
- C:/Users/jerem/Desktop/Awl-Identity-Spike/requested-windows-features.txt
- C:/Users/jerem/Desktop/Awl-Identity-Spike/scripts/Build-Spike.ps1
- C:/Users/jerem/Desktop/Awl-Identity-Spike/scripts/Compare-ExternalAcl.ps1
- C:/Users/jerem/Desktop/Awl-Identity-Spike/scripts/Validate-Review.ps1
- C:/Users/jerem/Desktop/Awl-Identity-Spike/external/Assets/StoreLogo.png
- C:/Users/jerem/Desktop/Awl-Identity-Spike/external/Assets/Square44x44Logo.png
- C:/Users/jerem/Desktop/Awl-Identity-Spike/external/Assets/Square150x150Logo.png
- C:/Users/jerem/Desktop/Awl-Identity-Spike/README.md

Local lint/evidence files are under review/: product Cargo baseline hashes, implied feature list, SDK lint output/metadata-only archive and final validation receipt. No executable, Cargo.lock, ACL snapshot or registration is present yet.

Product checkout changes only: AGENTS.md; docs/DECISIONS.md; docs/RIGHT_SYSTEM_PANEL.md; docs/NOTIFICATION_IDENTITY_SPIKE.md; docs/SYSTEM_CONFIGURATION_FEASIBILITY.md; docs/HANDOFF.md; docs/OWNER_VERIFICATION.md; docs/PROGRESS.md; docs/IDENTITY_SPIKE_REVIEW.md. No product Rust/Cargo files changed. Git read-only, no staging/commit.

Suggested documentation commit: `Prepare isolated identity spike review and radio toggle constraints`. The external crate is not included automatically in that product commit.
