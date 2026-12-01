# Production sparse identity design and side-effect checkpoint — 2026-11-30

Current scope: owner spike result + read-only ACL analysis + production DESIGN + test-only side-effect checks, then STOP for review. No production manifest edit, release/main-exe build, package registration, consent request, ACL change or panel implementation. Tests never read real notifications or mutate device settings. Frozen RIGHT_SYSTEM_PANEL.md gates stand.

## Owner-run spike evidence

Owner reports C/D/E/F PASS in ordinary PowerShell: baseline identity absent; registration true without elevation/certificate/policy change; identity present/matches; console STA RequestAccessAsync Allowed without custom window/framework; read succeeds, count7 of32 (not truncated), no contents materialized, references released, no timeout; rollback absent and final identity absent. These are OWNER observations, not an agent re-run. ACL equality was false after registration and rollback and is analyzed separately; it does not undo the successful API spike.

## Frozen side-effect checks before measurement

1. Exercise existing dock PID exclusion for own versus foreign synthetic process lifecycles, independent of AUMID selection. A dedicated hidden native window with two synthetic AUMID properties must round-trip property extraction and be absent from tracking; no other window is modified.
2. Existing/focused synthetic AUMID priority and cache tests must preserve identity routing, per-identity cache separation and classic-path normalization. Native artwork check uses a generated shortcut, no app launch or private image.
3. Existing unarmed hook3-cycle and synthetic quit/shutdown/emergency/Escape tests must clear hook/router/capture state; no physical keys generated or logged.
4. Native RegisterHotKey exclusivity/release uses a private synthetic Ctrl+Alt+Shift+F24 test chord across threads, not the owner's real quit chord. No physical input. Tests prove the native primitive, not actual registered production identity.
5. Audit actual startup/quit/single-instance/path/AUMID dependencies. Report missing or untested integration rather than claiming a production identity gate passed. No registration or product executable launch during these tests. Test-binary compilation is allowed by the requested side-effect tests; no product/main/release build.

Results pending. Production registration/identity coexistence, actual consent under the NEW family and actual product icon/quit behavior remain owner-run after a future reviewed identity-aware product build. No real feed is tested automatically.
