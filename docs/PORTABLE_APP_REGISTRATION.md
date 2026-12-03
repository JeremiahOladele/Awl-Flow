# Portable application discovery repair — 2026-11-30

Scope: make the owner-supplied portable executable discoverable through the existing Windows AppsFolder catalog, without broad filesystem scanning, changing launch identities, or launching it. No product build is needed if native registration fixes discovery.

Frozen acceptance before reproduction/repair: inspect AppsFolder for the requested entry (boolean only); create a user Start-menu shortcut to the exact supplied executable without overwriting another registration; re-read shortcut target and require exact equality; wait up to30 seconds for AppsFolder visibility; require a resolvable Shell item. Report booleans only in diagnostic output. Do not launch the application. Stop after at most three bounded repair attempts. Existing release directories/commands remain untouched. Owner then restarts Rust Awl (catalog loads at startup) and checks search/launch. This is a registration repair, not implementation of automatic discovery for arbitrary portable executable folders.

## Results

Before registration: requested AppsFolder display entry absent. The supplied path exists but is a directory named with an .exe suffix; it contains two executable files and exactly one non-console GUI candidate. Attempt1 creates Godot.lnk in the current user's Start-menu Programs folder, targeting that GUI executable inside the supplied directory. Existing registrations were not overwritten.

After registration: exact shortcut target preserved=true; AppsFolder entry present=true; catalog Shell item resolves=true; application launched=false. Diagnostic output is boolean-only in target/portable-registration.log. Registration appeared within the bounded30 s check. No executable was moved or modified.

No Rust/configuration changes, dependencies, filesystem indexing, image changes or new release. Workspace/format/native render gates were not rerun because only this reversible Windows shortcut and documentation changed. The latest delivered release remains target/dock-detail-actions-build with its existing SHA and command, and all older builds remain untouched.

Owner next step: quit the existing Rust Awl using Ctrl+Alt+Shift+Q, restart it with the latest command in HANDOFF.md, search for Godot and verify its real launch. Awl loads AppsFolder at startup, so an already running catalog needs that restart. Actual launch remains owner-run; no claim of a live launch here. Other portable apps need Windows app registration, such as a Start-menu shortcut; arbitrary Downloads executables are not automatically indexed.

Files changed: docs/PORTABLE_APP_REGISTRATION.md, docs/HANDOFF.md, docs/OWNER_VERIFICATION.md, docs/PROGRESS.md, docs/DECISIONS.md. The OS shortcut is outside Git. Git remains read-only; no staging/commit.
Suggested documentation commit: `Document portable application registration and Godot discovery repair`.

