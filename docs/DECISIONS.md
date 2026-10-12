# Awl decisions

Date: 2026-10-12. Architecture proposals await review; no implementation decisions below imply working functionality.

| ID | Status | Decision / rationale |
| --- | --- | --- |
| D001 | ACCEPTED — user requirement | Rust with `windows`; Win32, D2D/DWrite, DXGI flip-model chains and DirectComposition. Custom retained UI; compositor animations; prohibited frameworks/runtimes excluded. |
| D002 | ACCEPTED — user requirement | Event-driven operation; near-zero idle CPU and roughly 10–40 MB RAM target; one executable; PMv2 DPI and multiple monitors. Targets require measured evidence. |
| D003 | ACCEPTED — user requirement | One authoritative settings file; ZIP plugins, icon packs and saved templates. |
| D004 | ACCEPTED — user requirement | Explorer coexistence first; replacement shell last with safe revert. Honest progress, decisions, evidence and commits per completed piece. |
| D005 | PROPOSED | Workspace boundaries and dependency graph in ARCHITECTURE.md; only `Awl.exe` shipped. |
| D006 | PROPOSED — review before implementation | Windows 11 build 22621+ baseline for documented DWM acrylic. Exact HWND/material combination requires a feasibility gate. Build 22000 support needs another approved path. |
| D007 | PROPOSED | TOML schema v1, strict validation, transactional directory-notification hot reload and package pins. No settings split across plugins/registry. |
| D008 | PROPOSED — review before implementation | Declarative extensions first; executable native plugins hosted by the same exe in isolated AppContainer children. No in-process third-party code. Sandbox feasibility and process-tree RAM must pass gates. Wasm not selected under runtime prohibition. |
| D009 | RESEARCH FINDING / OPEN | Wallpaper Engine CLI supports current wallpaper path queries; reviewed public docs do not establish a universal external palette-change subscription. Event-driven universal adaptation remains unproven. No idle querying or capture loop approved. |
| D010 | PROPOSED | Signed, separate Alpha/Beta/Release channels with SemVer prereleases, side-by-side staging and rollback using the same exe as helper. |
| D011 | ACCEPTED — current task boundary | Documentation only now. Stop after delivery for user review; no Cargo skeleton or feature code until authorized. |

Evidence and sources: [ARCHITECTURE.md](ARCHITECTURE.md). Future entries must record date, changed choice, reason, approval where required, and affected gates. Never overwrite decision history to imply a proposal was previously accepted.
