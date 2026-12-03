# Versions and releases — owner decision 2026-12-03

## Version numbers: MAJOR.MINOR.PATCH

The version lives in `Cargo.toml` (`[workspace.package] version`). The exe logs it at startup ("Awl Flow vX.Y.Z"; "Awl-Rust-Dev" before 0.8.0).

- MAJOR: big milestones, public releases.
- MINOR: new features or sections (for example the Performance panel).
- PATCH: bug fixes only.

Each release raises exactly one number; the numbers to its right reset to 0.

History:
- 0.1.0 (2026-12-03): the first numbered version. It covers everything up to the Performance panel and its live-values fix (commit 705153e, exe SHA-256 F6EE6192…). That exe was built before numbering began, so its log still says "v0.0.0".
- 0.2.0 (2026-12-03): Performance panel values animate into place (gauges, bars, battery water fill), and new readings glide. releases/Awl-Rust-Dev-0.2.0.exe, SHA-256 61799880FE050FEB3BD87BE182C9E576C21F9EE87A9866B9776F9135D60C8A74.
- 0.3.0 (2026-12-03): Config sliders (frost, element contrast, animation speed, springiness) and the slower bell-curve Performance animation. releases/Awl-Rust-Dev-0.3.0.exe, SHA-256 C3C892E580835723F695AE8D0CE5A8EBE13947238AF179731910ECA5E07DD286.
- 0.4.0 (2026-12-03): Awl Capture: Print Screen opens screenshots and screen recording (Full screen, Window, Region; MP4 with microphone, quality list, recording pill) with a review page; Config switch. releases/Awl-Rust-Dev-0.4.0.exe, SHA-256 2D3815F0D5B39B0FF643E1DD229C87891ED2FCF570FE7D52D4C9762732308E52 (rebuilt with recording by owner decision; the step-1-only build C5282A4B… is replaced).
- 0.5.0 (2026-12-03): Awl Capture attached to the border (bar, review and recording report are sections of the border and ride down with the open topdash), recordings play inside the review panel, and the closed topdash's bump is gone. releases/Awl-Rust-Dev-0.5.0.exe, SHA-256 CAA2A298171871CD62B346C8B7EFC7F81B1D7CB54EE29DBA5ECACAD5E854F3EA.
- 0.5.1 (2026-12-03): bug fix: Awl Capture's bar was hidden under the picking layer (no Capture button), and Esc quit Awl (its hotkey shared the quit hotkey's id; also on the Performance panel). releases/Awl-Rust-Dev-0.5.1.exe, SHA-256 A438FAE7B10B616C49F3CA5E2481451B37927328022A453B02D8CC488B446912.
- 0.6.0 (2026-12-03): Awl Runner, an original runner game in the Notifications tab when there are no notifications (dot for new ones while playing); the recording report sits in the top-right corner joined to both borders and can be dragged; the move cursor over the capture region. releases/Awl-Rust-Dev-0.6.0.exe, SHA-256 CAF4C68D5FD500671B57FCC2247296A39EDEDE20854D4D3BB6F45167D713074C.
- 0.7.0 (2026-12-03): slower Awl Runner with a speed level every 100 points, jump and level-up sounds; the Awl detail shows the version; a working Calculator in search; "Coming soon" on Compressor, Converter, Quick Browse and Update; Config switch to start Awl at sign-in. releases/Awl-Rust-Dev-0.7.0.exe, SHA-256 B9817A068CC3B07CFFD89CEDD0267BF3E9841F4704F54BC912A836384B520D27.
- 1.0.0 (2026-12-03): first public release (AWL_100.md): Awl-Flow-Setup.exe (install for the user, no admin and no terminal; Start menu, Settings → Apps uninstall, optional start at sign-in), Update Awl from GitHub Releases, and a prompt at sign-in when a newer version is out ("Don't show again for this version"). Public repository JeremiahOladele/Awl-Flow.
- 0.8.0 (2026-12-03): renamed Awl Flow (owner): Awl-Flow.exe, data folder Awl-Flow (settings carried over once), package identity Awl.Flow, "Awl Flow v0.8.0" in the logo detail, auto-start value Awl-Flow. releases/Awl-Flow-0.8.0.exe, SHA-256 864EDA1F86F47452B9F749B4E81871FE146CCF626494BBBAED2DEF8806AF4C11.

## Building a release (no per-change folders)

The project had grown to about 91 GB because every change built into its own `target/<name>` folder (0.5–0.9 GB each), next to a 36 GB debug cache.

From now on (1.0.0 on, AWL_100.md):
1. Raise the version in `Cargo.toml`.
2. `cargo build --release -p awl`. This always uses `target/release`, which is reused and incremental. Never pass `--target-dir` for releases.
3. `cargo build --release -p awl-setup`. The setup carries `target/release/Awl-Flow.exe`, so build it second. To check it carries this exe, run `Awl-Flow-Setup.exe --files <empty folder>` and compare the hashes.
4. Copy both exes to `releases/Awl-Flow-<version>.exe` and `releases/Awl-Flow-Setup-<version>.exe`. `releases/` is git-ignored and keeps every shipped exe. Before 0.8.0 the releases were named Awl-Rust-Dev.
5. Commit, push `main` to `JeremiahOladele/Awl-Flow`, then publish a GitHub release tagged `v<version>` with `Awl-Flow-Setup-<version>.exe` attached under exactly that name. The updater only accepts that name, from that repository, at the latest non-draft, non-pre-release. It checks GitHub's SHA-256 digest of the file.
6. Installed copies update from search with `>Update Awl`, and at sign-in through the prompt. The owner's dev copy can still be updated with `.\tools\identity\Update-IdentityBinary.ps1 -Binary .\releases\Awl-Flow-<version>.exe`.

`target/` holds only rebuildable output; deleting it is always safe (`cargo clean`).

## Frozen references (outside `target`)

Kept in `evidence/baselines/` (git-ignored, local), so a clean never removes them:
- `identity-legacy-eight/`: the frozen CPU identity baseline frames;
- `pre-blur/Awl-Rust-Dev.exe`: the pre-blur reference binary for the identity script;
- `spring-gpu/`: the GPU identity frames of the accepted spring release, the reference for "GPU unchanged".

`tools/run-wallpaper-blur-legacy.ps1` now defaults to these paths.

## Clean-up of 2026-12-03

- `target/` held 91 GB in 259 folders: a 36 GB debug cache and one full release build per change. It was deleted after the frozen references were copied to `evidence/baselines/` and checked byte-for-byte.
- The project went from about 97 GB to about 5.7 GB. Almost all of what is left is `docs/evidence` (about 3 GB of timing traces from November and about 2 GB of image readbacks). It was kept: some of it is tracked in git as records, and deleting it is the owner's call.
- The first builds after the clean-up are slower while the caches refill.
- Owner, 2026-12-03: "Delete regenerable parts". `git clean -X` removed the git-ignored readbacks in `docs/evidence` (4,533 files, 1.97 GB, b1/b2 visual; untracked only, the `verified/` set kept). Tracked evidence (about 3.1 GB) is unchanged.
- After that: the project without `target` is 3.7 GB (`docs/evidence` 3.1 GB, `.git` 0.5 GB). `target` holds one debug and one release cache (about 5 GB in normal use) and grows only incrementally.
