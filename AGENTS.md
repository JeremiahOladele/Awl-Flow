# Awl-Rust: standing rules for agents

PROJECT: Awl is a native Windows 11 shell (Rust, Win32, DirectComposition, Direct2D/DirectWrite). One overlay HWND per monitor; a procedural border and sections drawn from one blended distance field. The project owner decides scope; you do not.

TECH RULES
- Rust with the `windows` crate. No egui, iced, slint, tauri, electron, WebView, WPF, WinUI.
- One rendered HWND per monitor. Do not add more without owner approval.
- Drawing and input come from ONE geometry source. The CPU f64 path is the reference/oracle.
- Event-driven: no idle polling, no animation work when nothing moves.
- Product name (owner, 2026-12-03, AWL_FLOW_RENAME.md): "Awl Flow". Identity: Awl-Flow.exe and its own data/log folder %LOCALAPPDATA%\Awl-Flow (Awl-Rust-Dev before 0.8.0; read only to carry settings over). NEVER touch the owner's WPF Awl (Awl Classic).
- Do not change Windows taskbar or display settings. No work-area reservation.

PROCESS RULES
- Work only on the authorized checkpoint. Stop and report at its end. Do not start the next one.
- Write acceptance metrics and frozen gates BEFORE measuring; never change them afterward.
- Never mark anything DONE from "it compiles". DONE needs tests and evidence. Say honestly what was NOT tested.
- No new oracles or certification machinery. If a metric fails but images look identical, report it and stop; the owner judges by eye.
- If an ACCEPTANCE GATE fails (tests, parity, idle, input, image identity): stop and report. Do not add machinery to rescue it. This does not apply to compile errors, type mismatches or borrow errors in code still being written; fix those and continue.
- For an authorized bug-fix slice, a failing reproduction of the targeted bug is the starting point, not a stop condition. Make at most three distinct bounded fix attempts, then report. Stop if all three fail or if an acceptance gate unrelated to the targeted repair fails. Do not weaken assertions or thresholds.
- Keep PROGRESS.md and DECISIONS.md honest and current. Record decisions with date and reason.
- At the end of every turn, update docs/HANDOFF.md with the current slice, last completed step, exact next step, open owner-run gates, branch name, and commands the owner should run.
- After every release, include its exact Command Prompt `start` line in the release report and docs/HANDOFF.md.
- Versions are MAJOR.MINOR.PATCH (docs/VERSIONING.md): major = big milestones/public releases, minor = new features, patch = bug fixes. Raise the version for every release, build with plain `cargo build --release -p awl` (never a per-change `--target-dir`), then `cargo build --release -p awl-setup`, and copy both exes to `releases/Awl-Flow-<version>.exe` and `releases/Awl-Flow-Setup-<version>.exe` (Awl-Rust-Dev-<version>.exe before 0.8.0). Public releases go to GitHub (JeremiahOladele/Awl-Flow, tag v<version>, setup attached; docs/VERSIONING.md). Frozen references live in `evidence/baselines/`.
- Privacy: use dedicated test windows only. Review every image before committing; no personal data.
- Automated tests must NEVER change a real radio, hotspot, airplane mode or any device setting. Use fake backends; real device mutations are owner-run only.
- Subagent/role reports (geometry, visual, input, window-tracking, performance-idle, adversarial) write tests and reports, not product code.

OWNER AUTHORITY
- Ask before: adding dependencies, changing architecture, adopting GPU rendering, relaxing any threshold.
