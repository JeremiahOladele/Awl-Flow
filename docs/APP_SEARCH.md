# Bottom app search — acceptance before measurement

2026-11-27. Owner put all wallpaper-blur amendments on hold; do not change them.
Implement a simple installed-app launcher as an existing bottom field section,
one overlay HWND per monitor, no extra UI framework or dependency.

Open by physical bottom edge contact across a centered activation span, or a
bare Windows-key tap. While running, suppress native Start for that tap and
preserve Windows-key combinations. Keyboard typing, Backspace, arrows, Enter,
Escape; mouse selection/launch; outside press closes. Windows shortcuts continue
to Windows and close search. No changes to Windows settings or persistent hooks.

Use read-only Windows AppsFolder app enumeration and existing shell artwork and
launch APIs. Index off UI thread, cap catalog; open with cached results and refresh
on opening, no polling. Names without .exe. Query selects installed catalog items,
never executes typed commands. Native text/layout conversion; IME composition and
clipboard paste are outside this simple slice.

Draw a themed rounded section growing from bottom border, results above an input
row, matching reference's basic arrangement. One geometry source for hit/draw.
No blinking idle caret or permanent animation. Keep runtime section indices used
by prior B4/power/background controls stable. Escape/close restores normal typing.

Gates: core ranking/layout/key routing, zero-depth border equivalence; workspace
and format; synthetic privacy-reviewed preview; native hook install/teardown with
interception unarmed; native section growth/movement and marked 10-second static
idle 0 presents/commits; corrected frozen CPU 8 and GPU 8 byte-identical; offline
release in a new directory and exact CMD run command. Stop/report on gate failure.
Physical Windows-key shortcut/Start suppression and real app launches need owner
verification. Git read-only; changed files and suggested commit in final report.

## STOP report - 2026-11-27

Implementation is present, but this slice is NOT validated or released.

- Core targeted app-search tests: 4 passed (ranking/navigation, DPI/height/hits,
  Windows tap/chord routing, zero-depth border equivalence).
- Format: passed (`cargo fmt --all -- --check`).
- `cargo test --offline --workspace` STOPPED in the first binary suite:
  18 passed, 1 failed, 15 ignored. Failure is the unchanged assertion at
  `apps/awl/src/shell_geometry.rs:190`,
  `shell_geometry::tests::hidden_and_revealed_edges_share_field_and_coverage`.
  `edge=2 open=true sample=1`: actual coverage true, expected false.
  In this fixture, bottom reveal must not expose the right-edge sample (955,270).
  The new search reserve increases bottom reveal reach; the failure indicates
  adjacent-edge isolation needs repair. No assertion, threshold or baseline changed.
- Remaining workspace suites did not run in this invocation. Targeted core run
  above is independent and does not imply a full workspace pass.
- Native growth/idle/preview and unarmed keyboard-hook lifecycle tests were added
  and compiled but NOT executed. CPU/GPU legacy comparisons NOT rerun.
- No synthetic image was produced for this slice; privacy review remains pending.
- No fresh release was built. Do not use an older executable as an app-search
  validation build. Physical Start suppression, Win shortcuts, focus and real
  installed-app launching are NOT verified.

Reproduce the blocking gate (from the repository):

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev shell_geometry::tests::hidden_and_revealed_edges_share_field_and_coverage -- --exact --nocapture
```

Stopped per AGENTS.md gate rule. Wallpaper blur remains on hold. Next authorized
repair should keep the assertion and isolate bottom-section reveal from adjacent
edges, then rerun the complete acceptance sequence above.

## Files changed for app search

New: `apps/awl/src/app_search.rs`, `apps/awl/src/app_search_tests.rs`,
`crates/core/src/app_search.rs`, `crates/platform/src/app_catalog.rs`,
`crates/platform/src/app_search.rs`, `crates/render/src/app_search.rs`,
`docs/APP_SEARCH.md`.

Modified: `apps/awl/src/main.rs`, `apps/awl/src/hover_detail.rs`,
`apps/awl/src/shell_geometry.rs`, `crates/core/src/lib.rs`,
`crates/platform/src/lib.rs`, `crates/platform/src/dock.rs`,
`crates/platform/src/edge_reveal.rs`, `crates/render/src/lib.rs`,
`crates/render/src/home.rs`, `docs/DECISIONS.md`, `docs/PROGRESS.md`,
`docs/OWNER_VERIFICATION.md`.

Other existing dirty files, including Cargo.lock and prior blur/legacy evidence,
are not new dependencies or changes introduced by app search. The existing
windows-core reference remains dev-only; no Cargo manifests were edited here.
Git was read-only. Suggested eventual commit after repair and validation:
`Add bottom app search with Windows-key toggle and native app catalog`.

## Authorized repair acceptance - 2026-11-27 (before repair measurements)

Keep shell_geometry.rs assertion unchanged. Reserve only centered search width
and actual animated depth; all edge reserves exclude every other rail. Exercise
all ordered edge pairs, search closed/half/full, 640x300, 960x540, 1920x1080,
3840x2160 DIP, DPI 96/120/144/192; original fixture must pass unchanged.
Win tap is primary. Edge activation requires 300 ms uninterrupted physical contact
inside the centered span; covering windows and revealed Explorer taskbar block it,
using D075's collapsed-taskbar distinction. Native one-shot timer, no idle polling.
No keyboard/query logging or diagnostics; native foreground input for text, no
text capture in low-level hook. Preserve quit hotkey and Escape capture cleanup.
Unhook on normal quit, shutdown, recovery and panic where possible; native teardown
test required. Resolve the conflict between strict key pass-through and delayed
bare-Win classification before implementing a chord forwarding exception.
Then all workspace/format, native lifecycle/growth/10s idle, privacy-reviewed
synthetic preview, CPU8/GPU8 legacy comparisons, fresh offline release in a NEW
target directory. No threshold/baseline changes; stop on failed metric.

## Repair attempt STOP - 2026-11-27

Owner approved bounded first-chord forwarding (fixed two-event native forward,
no keystroke queue or logging). This approval is recorded; the forwarding/safety
rewrite has NOT been implemented. Do not treat the current queued replay hook as
meeting the amended safety requirements, and do not run it for owner acceptance.

Attempted geometry repair replaced whole-edge cropping with shared rectangular
reveal islands and passed search growth into runtime window/opaque coverage.
Original assertion remains textually unchanged (line moved due to added tests).

Command executed:

```cmd
cargo test --offline -p awl --bin Awl-Rust-Dev shell_geometry::tests
```

Result: **1 passed / 3 failed**. STOP per AGENTS.md.

1. Original edge-coverage test and new edge-pair matrix both fail during field
   construction with `duplicate window lifecycle order`. The rectangular
   subtraction incorrectly gives multiple pieces of one window the same
   creation_id. This is a mistake in this repair, not a baseline problem.
2. New exact search-span test fails at 640x300 DIP: actual left boundary 90.8,
   expected 60.0; remaining bounds 237/580/300 match. The cross-edge guard clips
   the centered span too far inward. This additional failure must be resolved
   without changing the accepted extent or weakening any assertion.
3. `no_reveal_preserves_raw_coverage` passes.

No further implementation or measurement after this failed gate. Full workspace,
format-check gate, native lifecycle/quit/Escape/growth/idle checks, synthetic
preview, CPU8/GPU8 and new offline release have NOT run in this repair attempt.
No validated executable/run command can be supplied yet. No Cargo feature,
dependency, baseline or assertion was changed. Git writes were not performed.

Files modified in this repair attempt: `apps/awl/src/shell_geometry.rs`,
`apps/awl/src/main.rs`, `docs/APP_SEARCH.md`, `docs/DECISIONS.md`,
`docs/PROGRESS.md`, `docs/OWNER_VERIFICATION.md`. Existing app-search and prior
blur changes remain in the workspace; the full app-search file list is above.
Suggested eventual commit after successful validation:
`Isolate app-search reveal and harden Windows-key routing`.

### Remaining keyboard and taskbar requirements (not implemented/verified)

- Replace heap-backed key replay and callback mutexes with the approved bounded
  first-chord forward; no stored keystroke history/query diagnostics. All other
  keys pass natively. Typed text must continue through foreground overlay
  WM_CHAR, not the low-level hook. Native foreground denial must leave typing
  with its current target and show a non-sensitive focus hint/close safely.
- Unhook on quit, shutdown, device recovery and panic where possible. Forced
  termination/secure desktop must fail back to Windows; no secure-desktop hook
  or input collection. Native teardown, quit while searching, Escape releasing
  capture and restoring ordinary typing still require tests.
- Owner decision: Windows tap is primary; bottom span requires 300 ms dwell,
  blocked by any window owning the edge or revealed Explorer taskbar. Preserve
  D075 yield: collapsed thin taskbar does not carve a large bite; revealed native
  taskbar wins over edge activation. No polling.
- Document integrity/UIPI and secure-desktop behavior, including native focus or
  forwarding failure; do not assume hooks can control elevated/secure targets.

Microsoft references consulted for the pending safety work:
https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc
https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-registerhotkey

## Second authorized repair plan - before measurements (2026-11-27)

Owner explicitly authorized unique `(creation_id, piece_index)` ordering for
split window coverage; keep all assertions unchanged. Unsplittable legacy and
fixture windows receive piece_index=0; split pieces keep their real creation_id
and deterministic piece_index. Core still rejects duplicate complete order keys.
No change to the window budget, field math or legacy baselines.

640x300 span diagnosis: left rail46.8 plus merge40 plus fringe4 produced guard90.8;
right rail12 plus merge40 plus fringe4 produced guard56. Nominal search spans
[60,580]. Clipping to those guards yielded [90.8,580], asymmetric insets90.8/60.
Search should exclude the actual adjacent rails, not their blend guard. Its
horizontal guard now uses the same max(left rail,right rail) on both ends;
vertical extent is actual growth depth, bounded only by the actual top rail.
Log synthetic span geometry at each frozen fixture size/growth, never query text.
Rerun shell_geometry::tests, then full APP_SEARCH.md gate sequence. Assertions
and thresholds stay unchanged. Mask-key replacement is proposal-only this turn;
no new hook behavior is authorized by asking for that proposal.

## Geometry repair PASS - 2026-11-27 (supersedes geometry STOP entries)

Unique (creation_id,piece_index) ordering and symmetric actual-rail span guards
repair both blockers without changing an assertion. Geometry4/4; workspace171
passed/65 ignored; format pass; unarmed native hook3 cycles; native growth stable
surface IDs,0 rebuilds/empty commits; marked10s idle0/0; synthetic image privacy
reviewed; fresh offline release new target/app-search-repair2-build; CPU8/GPU8
byte-identical, extra pre-blur CPU8/8. Complete commands, exact build hash and
changed-file list in APP_SEARCH_REPAIR_REPORT.md. Mask-key alternative is a
separate proposal in APP_SEARCH_MASK_KEY_PROPOSAL.md, not enabled. Existing
replay hook,300ms/taskbar dwell and expanded keyboard safety remain pending;
this is a geometry/render inspection build, not acceptance of those behaviors.

## Icon/focus/opacity slice acceptance - before measurements (2026-11-27)

Owner requests proper catalog artwork, selected/focused search field with typing
cursor, and overall border opacity95%. Use the enumerated AppsFolder shell item
for artwork, not only reparsing its abstract launch identifier. Preserve existing
shell icon decoding/ownership; no new dependency/feature. Focus appearance must
track actual native input focus, including empty query; render a visible steady
caret (no idle blinking/presents), text and caret remain clipped for long query.
Keep all existing assertions/baselines. Workspace/format; native shell-artwork
smoke with counts only (never export installed names/icons); synthetic preview;
native growth/10s static idle0/0; CPU8/GPU8 legacy byte identity; fresh offline
release in a new directory. Stop/report on failed gate. Keyboard replacement and
300ms/taskbar dwell remain outside this visual slice.

## Visual slice PASS - 2026-11-27

Original AppsFolder item artwork fixes the generic outline fallback; selected
input now tracks real native focus with readable placeholder/search glyph,
clipped query and steady caret. Normal profile border opacity is95%.
Workspace171/0failed/66ignored, format pass; native original-item artwork64/64
(no names/images exported); native motion stable IDs/0rebuilds/0empty commits;
10s static idle0/0; synthetic preview reviewed; new offline release in
app-search-visual-build; CPU8/GPU8 byte-identical plus pre-blur CPU8/8.
No baseline/assertion/feature/dependency changes. APP_SEARCH_VISUAL_FIX.md has
commands, build hash, image and file list. Keyboard/dwell work remains pending.

## Favorites/hidden/hover slice acceptance - before measurements (2026-11-27)

Owner: remove focused input outline (keep focus fill/caret); taller rows52-DIP
pitch/48-DIP height; names max36 Unicode scalar characters then... and pixel-fit
ellipsis; right-edge heart and eye controls with independent hit regions (must
not launch); favorite-first results; hidden excluded from normal search. Owner
approved an explicit Hidden apps view from an eye button in the input for restore.
Persist only favorite/hidden stable app identities in the Rust dev app's local
preferences file, never queries; no new dependency/Windows feature. Highlight
slides/stretches with finite<=180ms settle and continuous dt=0 reversal; reuse
existing hover timing/amplitude constants, no idle work. Test ranking/visibility,
Unicode truncation, action hitboxes, persistence, hover continuity/settle; all
existing assertions unchanged. Workspace/format, synthetic preview (generated
names/artwork only), native growth/10s idle0/0, CPU8/GPU8 byte identity, fresh
offline release in NEW directory. Stop/report on any failed gate.

## Favorites/hidden/hover slice PASS - 2026-11-27

Focused input outline removed. Rows52/48DIP;36-character cap plus fit ellipsis.
Separate heart/eye targets; favorites first; hidden excluded even for exact name;
owner-approved Hidden apps mode restores via slashed eye. Choices persist only
as app identities in Rust dev local preferences, never queries. Elastic hover
uses existing80/180ms lead/trail and shared amplitude constants; tested strong
stretch, continuous reversal and finite settle. Workspace175pass/66ignored,
format pass; preference replacement/rollback tests pass; native growth/hover
stableIDs/0rebuilds/0empty commits; marked10s idle0/0; synthetic preview reviewed;
fresh offline search-favorites-build; CPU8/GPU8 byte-identical plus8 pre-blur CPU
controls. No assertion/baseline/feature/dependency/Git changes. Full commands,
file list, preview/build hashes: APP_SEARCH_FAVORITES.md. Stop/report.

## Opaque/subtitles/icon-motion slice acceptance - before measurements (2026-11-27)

Owner: normal entire border100% opaque; quieter highlight closer to section
background; animated favorite/hide controls instead of snapping; retrieve app
subtitles where Windows supplies useful local metadata. No web scraping/guessed
marketing text; duplicate/empty/unresolved descriptions omitted. Title above a
clipped subtitle when available, otherwise vertically centered title. Read-only
Shell properties on catalog worker, existing APIs/features only. Favorite fill,
click pulse, eye strike/blink interpolate finitely; hide/restore fades departing
row while removing it immediately from actionable normal search, with smooth
remaining-row motion. No idle work; preserve<=180ms hover settle/continuity and
all existing assertions. Tests metadata cleaning, reversible icon transitions,
hidden ghost noninteractivity/finite retirement, workspace/format; native preview
and10s idle0/0; CPU8/GPU8 legacy identity; fresh offline release NEW directory.
Stop/report on failed gate. Keyboard/blur amendments remain outside this slice.

Description coverage finding: AppsFolder-only native check returned0/183 useful
subtitles (no names/text exported); this is a valid missing-metadata fallback,
not a failed gate. Before final measurement add one bounded local fallback:
read Start-menu Programs/CommonPrograms shortcuts, their registered comment or
resolved-target Shell description; match unambiguous friendly names only.
Read-only on the existing worker; cap4096 visited entries/depth8, skip symlinks,
no launching, network, registry or package-setting changes. Duplicate shortcut
names are omitted rather than guessed. No marketing text is fabricated.

## Opaque/subtitles/icon-motion slice PASS - 2026-11-27

Normal border100% opaque; hover blends82% border/18% hover color. Favorite fill
and click pulse, eye strike/blink, row fade/reflow are finite and reversible;
hidden outgoing decorations cannot launch. Useful local metadata subtitles show
below raised names; unavailable entries keep centered names. AppsFolder-only
coverage0/183; bounded shortcut/target metadata fallback gives77/183. No invented
marketing text or names/descriptions exported in coverage evidence. Fitted
labels cached (256 cap), no per-frame metadata I/O. Workspace177pass/67ignored,
format pass; native coverage and synthetic animation/idle0/0 pass; reviewed
synthetic preview; new offline search-polish-build; CPU8/GPU8 byte-identical plus
8 pre-blur CPU controls. No baseline/assertion/feature/dependency/Git changes.
Commands, hashes, file list and limits: APP_SEARCH_POLISH.md. Stop/report.

## Search opening-source behavior acceptance - before measurements (2026-11-27)

Owner: both Win and bottom-edge opening automatically focus typing. Edge-opened
search closes when the cursor leaves its section; Win-opened search stays when
cursor leaves, closing via Win toggle/outside click (retain existing Escape and
focus-loss dismissal). Record opening source per session; later bottom contact
must not downgrade/replace an open keyboard session, including other monitors.
Use shared full fitted section bounds in physical/global coordinates for leave
and outside-click checks, so expansion does not self-cancel at the bottom edge.
Reconcile on native input/leave/wake events, no polling/timer/new hook. One deferred
focus attempt if initial acquisition fails; no input-queue attachment/hacks or
hook-based typing fallback. Focus refusal shows a generic click-to-type hint.
Test source policy/DPIs/monitor offsets, stale-leave/edge-open versus sticky
sessions; native focus/text/capture cleanup; workspace/format, native growth/10s
idle0/0; CPU8/GPU8 byte identity; fresh offline release NEW directory. Preserve
all existing assertions. Stop/report if a gate fails. No new dependency/features.

## Search opening-source result - 2026-11-28

PASS for owner verification: both paths request native focus, edge-opened search
closes on pointer exit, keyboard-opened search remains, and later edge contact
cannot replace it. Shared physical bounds cover DPI/offset/odd-width activation.
Workspace178pass/68ignored; format/native focus+text+capture cleanup and native
motion/stable surfaces/10s idle0/0 pass. Fresh offline search-entry-build passes
CPU8/GPU8 byte identity plus8 pre-blur CPU controls. Real hardware Win/edge and
foreground policy behavior remain owner checks. No baseline/assertion/dependency/
feature changes or Git writes. Stop/report; APP_SEARCH_ENTRY.md lists evidence,
command, limitations and files. Older hook/dwell and blur work remain pending.

## Scroll/order/drop acceptance - before measurements (2026-11-28)

Owner: wheel scrolling reaches the full installed-app list; favorites retain the
order they were favorited, including after restart. Filtering removes unmatched
rows as hit targets immediately and bottom-aligns survivors above the search
field, with finite small overshoot on downward reflow. Preserve existing source
focus/dismissal, favorite/hide persistence and all assertions/baselines. Test
scroll bounds/high-resolution deltas and keyboard visibility, saved order and
refavorite order, filtering geometry, continuous retarget and finite settle.
Run workspace/format, native synthetic motion+idle0/0, CPU8/GPU8 comparisons and
fresh offline release in a new target directory. Stop on failed gate.

## Side exit/content-fit amendment - before measurements (2026-11-28)

Owner replaces the prior STOP proposal: removed rows slide rapidly sideways,
then surviving rows drop/bounce. Resize the section to actual visible results,
anchored at the bottom. Hold its old height during departure, then ease to the
new height. Share animated bounds with renderer, section depth, edge retention
and outside-click checks. Keep removed decorations noninteractive immediately.
Retain scroll/order acceptance and existing assertions. Add sequencing, reversal,
content-fit and hit-geometry tests; run first core gate then workspace/format,
native synthetic fixture/idle, legacy CPU8/GPU8 and new offline release. Stop on
failure, no assertion/baseline changes.

## Zero-time repair authorized - before rerun (2026-11-28)

Owner permits preserving exact position when no animation time elapsed. RowEase
returns its active state without polynomial evaluation for dt<=0. Keep every
assertion unchanged. Rerun the amended core gate first, then the frozen scroll/
order/drop/content-fit acceptance sequence. Stop on any failed gate.

## Scroll/order/drop/content-fit result - 2026-11-28

PASS for owner verification. Zero-time repair preserves exact row positions;
11/11 core tests pass without changing assertions. Removed rows exit sideways
over80ms, survivors drop/bounce over110ms, content-fit section height follows
shared animated bounds. Wheel scroll/partial deltas/clamps/keyboard visibility
and favorite saved order/refavorite append tested. Workspace182pass/69ignored,
format, native fitted sequence/stable IDs/zero rebuilds/empty commits, common
focus/text/capture cleanup and marked10s idle0/0 pass. Synthetic six-frame preview
privacy-reviewed. New offline search-fit-build release; CPU8/GPU8 byte identity
plus8 pre-blur CPU controls pass. No assertion/baseline/dependency/feature changes
or Git writes. Stop/report: APP_SEARCH_SCROLL.md; owner checks still pending.

## Reference-motion acceptance - before measurements (2026-11-28)

Owner requests matching the uploaded42-frame30fps reference: springy row landing
and panel-top resize overshoot, fixed bottom input. Preserve prior side-exit
sequence, scrolling/favorite order, exact dt0 reversal and all assertions.
Tune finite row/section motion, retain no idle tail and shared draw/input/depth.
Reference observations are visual, not a pixel-identical specification; do not
copy app identities/artwork from reference into generated evidence. Add response
shape/settle checks; run core first, workspace/format, native fit+idle/focus,
synthetic privacy preview, fresh offline release NEW directory and CPU8/GPU8
legacy comparisons. Stop if a gate fails; no threshold/baseline changes.

## Reference-motion result - 2026-11-28

PASS for owner visual verification. Reviewed42-frame30fps reference. Tuned60ms
side exit and150ms finite damped landing for rows and section top: overshoot,
smaller rebound, exact settle; guard prevents resize clipping live rows. Exact
dt<=0 guard and all previous assertions remain. Core12/workspace183pass69ignored,
format/native fit+motion/stable IDs/zero rebuilds+empty commits/10s idle0/0/focus
cleanup pass. Generated-only preview privacy-reviewed. Fresh offline
search-reference-build and CPU8/GPU8/pre-blur CPU8 byte identity pass; receipt
hash matches build. Owner comparison is visual, not pixel-identical certification.
Stop/report. APP_SEARCH_REFERENCE.md includes command/hash/files/limits.

## Reopen-focus repair acceptance - before measurements (2026-11-28)

Owner reports typing focus depends on prior search session focus for both Win
and edge opening. Explicitly reacquire foreground+keyboard focus per session;
refresh changed NOACTIVATE style, follow native activation/focus notifications,
verify once after the opening callback, reject stale session requests/losses.
Do not treat local SetFocus as foreground permission. No injected activation
keys, input-queue attachment, focus polling or new timer/dependency/features.
Test cold/reopen/previously-unfocused/hidden and delayed local focus loss,
stale deferred requests and session notifications; preserve all assertions.
Run workspace/format, native focus regression+original focus+hook teardown,
native motion+idle0/0, fresh offline release NEW dir and CPU8/GPU8 comparisons.
OS foreground denial must remain honest; real physical Win/edge across processes
still requires owner verification. Stop on any failed gate.

## Reopen-focus repair result - 2026-11-28

PASS for owner verification: apply activatable style, reacquire actual foreground
and keyboard focus per session, clear local focus on close, always queue one
post-opening verification, follow native focus notifications, reject stale
generation requests/losses. No hook-text fallback or forced activation tricks.
New native4-scenario/8-opening regression passes without retained focus, including
visible/hidden windows and deliberate opening-time reset. Original focus/text/
capture and3-cycle unarmed hook teardown pass. Workspace183pass/70ignored, format,
native fit/motion/stable surfaces/no rebuilds+empty commits/10s idle0/0 pass.
Fresh offline search-refocus-build and CPU8/GPU8/pre-blur CPU8 byte identity pass;
receipt hash verified. No baseline/assertion/dependency/feature changes; Git
read-only. Exact owner cross-process Win/edge permission case remains an owner
check; Windows denial retains generic click hint. APP_SEARCH_REFOCUS.md.

## Custom descriptions/default-list acceptance - before measurements (2026-11-28)

Owner: editable local description database overriding metadata (including missing
metadata); blank search opens favorites in saved order then alphabetical apps,
full fitted height. Only nonblank queries resize; loading must not shrink to an
empty minimum. Use versioned config/app-descriptions.json beside chosen awl.toml,
existing JSON dependency, read on existing catalog worker at startup/open, no
polling. Bound input; malformed database falls back to metadata with generic
warning, never overwrites owner edits. Refresh description revision on edits.
Tests: custom/missing/blank/fallback/case/limits, warm reopen default ordering,
blank/loading full size, query-only resize and clear. Existing fit-motion fixture
will explicitly enter a query to exercise new query-only policy; keep assertions.
Run core first, workspace/format, native fit+idle/focus/reopen, privacy-reviewed
synthetic preview and new offline release NEW dir, CPU8/GPU8 legacy comparisons.
Stop on any failed gate; no assertions/baselines/dependencies/features changed.

## Custom descriptions/default-list STOP - 2026-11-28

Implemented editable config/app-descriptions.json, metadata override/fill/blank
suppression, bounded read on existing catalog worker each startup/open, generic
invalid-file warning without overwrites; revision refresh on edits. Blank/loading
full-size default list, favorites then alphabetic apps; query-only fit. Core13,
workspace188pass70ignored, format, native synthetic custom subtitle/fit and native
motion/stable IDs/no rebuilds+empty commits/10s idle0/0 pass. Existing native focus
gate then FAILED: Native focus refused on dedicated fixture, platform/app_search.rs
:517. Exact foreground/local-focus cause not diagnosed; focus logic unchanged in
this slice. STOP: no retries/repairs, reopen regression/new release/legacy gates
and privacy preview review NOT RUN. All assertions retained. APP_SEARCH_DESCRIPTIONS.md.

## Handoff continuation — frozen before new measurements, 2026-11-28

Owner closes both native foreground gates with normal-session PASS, recorded in
OWNER_VERIFICATION.md and DECISIONS.md. Do not rerun those gates in the sandbox.
Run in this order: fresh offline release NEW target/search-handoff-build, existing
complete-input CPU8/GPU8 byte identity, generated-only native search preview and
privacy review, then the authorized keyboard/dwell amendments. No baseline,
threshold or assertion relaxation; stop at any failed gate.

Safety acceptance remains: no keys/queries in logs or hook event history; tiny
callback with bounded first-chord forwarding only (already owner-approved),
other input native pass-through, native foreground text input, Win tap primary,
Escape releases capture/restores typing, quit chord remains available while open.
Unhook on quit, shutdown, recovery and unwinding. Test teardown with interception
unarmed; distinguish it from owner physical Win/Start/chord acceptance. Document
UIPI/elevated-window and secure-desktop limitations.

Bottom contact requires 300 ms continuous dwell within the shared centered span;
leave cancels. Revealed Explorer taskbar or a covering window owning that edge
blocks activation, independently of carving preference; collapsed taskbar follows
D075. One-shot deadline wake, never idle polling. Tests must distinguish 299 ms
from 300 ms, cancellation/reentry, blockers and collapsed/revealed taskbar. After
product changes run the existing workspace/format/native motion/10s idle gates,
unarmed teardown, rebuild and repeat byte identity. Owner hardware checks remain
explicitly open until reported; no real power actions or personal desktop capture.

## Continuation result — STOP at workspace compilation, 2026-11-28

Before keyboard/dwell amendments:

| Check | Result / receipt |
| --- | --- |
| New offline release | PASS, NEW target/search-handoff-build, 2m50s; target/search-handoff-release.log |
| CPU8/GPU8 | PASS byte-identical, plus pre-blur CPU8; target/search-handoff-legacy/receipt.json |
| Generated native fit preview | PASS six exports, stable IDs, zero rebuilds/empty commits; target/search-handoff-preview.log |
| Privacy | All six frames reviewed, generated-only; target/search-handoff-review/review-sheet.png |

Release SHA256: D739C2AA12E78C8D194281D51385E68922A34295E46806FEE064259735C5961C.
Preview SHA256: D170B8E6651195584A8426F43CF11AB7BEC35BAB554F5946F9347172DD5B8211.
Exact commands:
```cmd
cargo build --offline --release -p awl --target-dir target/search-handoff-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-handoff-build/release/Awl-Rust-Dev.exe -Output target/search-handoff-legacy
```
CMD launch for this PRE-AMENDMENT snapshot only, not safety acceptance:
```cmd
start "" ".\target\search-handoff-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-handoff-owner.log
```

Source audit found queued callback replay, immediate edge opening and retained
recovery hook. Owner said continue. Drafts use BareWin flags in callback-local
Cell, atomic payload-free controls, fixed two-event first-chord forwarding and
native subsequent keys. No callback mutex, heap queue, logging, query conversion,
renderer or filesystem work. Native foreground WM_CHAR remains text input.
Edge deadline is one-shot with epoch-based leave/reentry cancellation and exact
tracked edge ownership. Revealed taskbar blocks independently of carving policy;
D075 <=8 px collapsed-taskbar exception retained. Recovery removes/reinstalls the
hook; WM_ENDSESSION and payload-free panic handler explicitly unhook.

| Post-amendment gate | Result |
| --- | --- |
| Core search plus actual routing/dwell | PASS15, target/search-safety-core.log |
| Collapsed/revealed taskbar and covering-window blockers | PASS1, target/search-safety-edge.log |
| Format | PASS, target/search-safety-format.log |
| Workspace | COMPILE FAIL E0277, target/search-safety-workspace.log |
| Native unarmed teardown/quit/shutdown/emergency | NOT EXECUTED |
| Native motion/10s idle, amended release and repeat byte identity | NOT RUN |

Failure introduced here: main.rs:2532 uses resume_input()? in a Windows-error
closure but resume_input returns Box<dyn Error>. STOP per AGENTS; no type repair,
rerun or later measurements. Source unfinished, NOT DONE. No new crates/features,
baseline/threshold changes or Git writes. Existing core assertions unchanged;
native teardown assertions translated to replacement state, adding zero-HOOK.
Old WinKeys tests remain unchanged; new tests exercise production BareWin.
Both owner-run focus gates remain closed. Physical Win/Start/chords, outside
click, real launch, Escape typing, quit and actual taskbar remain owner checks.
OWNER_VERIFICATION.md has the short checklist and elevated/UIPI limitations.

Changed: apps/awl/src/{app_search,main}.rs; crates/core/src/app_search.rs;
crates/platform/src/{app_search,edge_reveal,tracking}.rs; AGENTS.md;
docs/{APP_SEARCH,APP_SEARCH_DESCRIPTIONS,OWNER_VERIFICATION,PROGRESS,DECISIONS,HANDOFF}.md.
Pre-existing Cargo.lock and assets/ preserved. Suggested commit:
`WIP: bound search keyboard routing and edge dwell; record compile stop`.

## Owner stop-rule clarification and final acceptance — frozen 2026-11-28

Compilation errors are implementation work, not failed acceptance gates. Fix
the fixed-message platform-boundary conversion and finish this slice. Existing
core/workspace/format, 300 ms/blocker, native lifecycle and motion/10s idle,
CPU8/GPU8 identity thresholds remain unchanged. Native armed install/teardown:
three clean cycles, hook/owner/forwarding flags zero after each; no generated
hardware keys. Unarmed quit/shutdown/emergency and Escape dispatch must release
active search state without needing real foreground permission. Distinguish
these native fixtures from owner physical typing/Start/chords checks. No new
oracle/certification machinery. Stop for any failed acceptance assertion.

Keep search-handoff-build and its exact run command as last validated pre-hook
build. NEW final release target: target/search-hook-final-build. No overwrite of
the pre-hook build or its logs. Owner checklist includes actual Win+E/R/D, Start
suppression, outside click, real launch and the real auto-hidden Explorer taskbar.

## Final software result — 2026-11-28, OWNER HARDWARE ACCEPTANCE OPEN

The compile/type mismatch is fixed at the existing platform boundary, with the
constant message "Search input restart failed". No key codes, query text or
owner descriptions enter product error/log strings. No product source changed
after the final release. Pre-hook snapshot/command above remain unchanged.

| Check | Result | Receipt |
| --- | --- | --- |
| Workspace | PASS191,0 failed,72 ignored (includes core15 and edge-blocker1) | target/search-hook-final-workspace.log |
| Format | PASS | target/search-hook-final-format.log |
| Fresh offline release | PASS, NEW search-hook-final-build,2m10s | target/search-hook-final-release.log |
| Native hook unarmed | PASS3 clean install/teardown cycles | target/search-hook-final-unarmed.log |
| Native hook armed | PASS3 clean install/teardown cycles; no hardware keys generated | target/search-hook-final-armed.log |
| Native quit/shutdown/emergency/Escape | PASS4 unarmed scenarios; zero hook/owner/active markers; reinstall works | target/search-hook-final-shutdown.log |
| Search motion/marked10s idle | PASS stable IDs,0 rebuilds/empty commits; presents/commits delta0/0 from204/51 | target/search-hook-final-idle.log |
| CPU8/GPU8 legacy identity | PASS byte-identical, plus pre-blur CPU8 | target/search-hook-final-legacy/receipt.json |
| Generated preview privacy | All14 motion frames reviewed; UI design unchanged | target/search-hook-final-review/motion-review.png |

Build SHA256: 220D550FA4F245DB871C352889CD241350E359CC0EF5F98EE943FF93BD661136.
Review sheet SHA256: 5E8FA931E3E7E4525B76007CF1F970433E3B184DA62C1576588F9CBF334C38B0.
Existing release warning remains unused shell_geometry::reach.

Callback: fixed Win classification flags in thread-local Cell; no locks, heap
queue, I/O, renderer calls or text collection. The already-approved first-chord
two-event batch is the sole forwarding exception. Subsequent keys/repeats/up
events pass natively. A single atomic control snapshot preserves tap/chord order
without a key queue. Failed/partial forwarding disarms interception and passes
the physical event, with bounded Win-up cleanup after partial insertion; native
failure injection was NOT run. Native window messages alone feed search editing.

Win tap is primary. Centered edge uses >=300 ms uninterrupted contact, cancelled
on leave/reentry or blockers. Revealed Explorer/covering windows own the edge
regardless of carving policy; collapsed <=8 px follows D075. One-shot timer has
no idle polling. Escape releases native input immediately, then controller closes.
Quit removes hook/deadline before exit work and HWND destruction. Shutdown and
panic explicitly disarm/unhook; Search drop unhooks before catalog-worker drop.
Recovery suspends before renderer resources are replaced and reinstalls afterward.

Limits: armed lifecycle does not prove physical Win/Start/chord delivery or
foreground acquisition. Synthetic WM_HOTKEY dispatch proves the open-search quit
path, not a physical chord. Escape fixture proves native search consumption ends;
real cross-process typing/capture recovery remains owner-run. No real application
launch, power action, desktop capture, OS setting or secure-desktop action occurred.
Full renderer device-loss recovery with active search was source-reviewed but
NOT exercised end to end; Input teardown/reinstall was exercised. Static10s scene
idle is not clock-aware full-shell ETW or leak certification. Both owner-reported
focus gates remain closed and were not rerun. No weaker gate, new oracle, crate,
feature or extra product HWND. Stop here; wallpaper blur stays on hold.

Reproduce from repository root (the release target was NEW on this run):
```cmd
cargo test --offline --workspace
cargo fmt --all -- --check
cargo build --offline --release -p awl --target-dir target/search-hook-final-build
cargo test --offline -p awl-platform --lib app_search::tests::search_hook_unarmed_teardown -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::search_hook_armed_teardown -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_search::tests::search_quit_shutdown_and_emergency_teardown_unarmed -- --ignored --exact --nocapture
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-hook-final-build/release/Awl-Rust-Dev.exe -Output target/search-hook-final-legacy
```

Close the prior Rust Awl with Ctrl+Alt+Shift+Q. Owner verification CMD:
```cmd
start "" ".\target\search-hook-final-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-hook-final-owner.log
```
Owner hardware checklist: OWNER_VERIFICATION.md. Last validated pre-hook build,
unchanged exact command, branch and next step: HANDOFF.md. Changed files remain
the source/docs listed in the preceding continuation. Suggested commit:
`Harden app search keyboard routing, lifecycle and edge dwell`.

## Launch repair — acceptance frozen before measurements, 2026-11-28

Owner reports click and Enter both reach the generic launch failure. Shared
launch function currently treats Shell parsing identities as file paths and
tries packaged activation for desktop IDs. Repair only selected-item default
command dispatch, preserving the catalog identity/shortcut arguments. Use
existing IShellItem/IContextMenu APIs, not new crate/features or query execution.
No owner app names, launch identities or descriptions in logs/evidence.

Frozen gates: empty/NUL targets fail with fixed generic error; native generated
shortcut invokes a dedicated helper, preserving its Unicode/space path argument
and writing the generated receipt within5s; first32 live AppsFolder defaults
resolve without launching (counts only, every examined item must resolve);
workspace/format; native static10s idle0/0; fresh offline release in NEW
target/search-launch-fix-build and unchanged CPU8/GPU8 byte identity. Stop on a
failed acceptance assertion; fix compilation errors normally. Real installed-app
launches, mouse/Enter and foreground behavior remain owner verification. No UI
design change, screenshots, real power actions or OS settings changes.

## Launch repair result — STOP, 2026-11-28

Current draft replaces file-oriented ShellExecuteW/blanket packaged activation
with selected IShellItem -> BHID_SFUIObject/IContextMenu -> registered default
command. An unshown native menu obtains the default command offset; RAII destroys
it on all paths. No new HWND, dependency or Windows feature. Only catalog target
is used; query text is never executable. Public errors remain fixed/generic.

| Gate | Result | Receipt |
| --- | --- | --- |
| Compile preflight | PASS | target/search-launch-fix-check.log |
| Dedicated helper build | PASS | target/search-launch-fix-fixture-build.log |
| Invalid empty/NUL targets | PASS, fixed error only | target/search-launch-fix-invalid.log |
| Generated shortcut actual launch | PASS, arguments and Unicode/space receipt preserved | target/search-launch-fix-native.log |
| First32 live AppsFolder default commands, read-only | FAIL HRESULT0x80070002, file not found | target/search-launch-fix-catalog.log |
| Workspace/format-check/native idle/release/CPU8/GPU8 after repair | NOT RUN after failed gate | None |

No installed application, power action or personal desktop capture was invoked.
The fixture helper only writes its generated receipt and exits. Failure occurred
inside default_command; whether parsing, binding or default-command discovery
failed is unconfirmed. No additional instrumentation, fixes or retries after
the failed gate. Source incomplete; no new release or start line for this draft.
Existing release start lines remain preserved in HANDOFF.md and are not a fix.

Exact executed commands:
```cmd
cargo build --offline -p awl-platform --example search_launch_fixture
cargo test --offline -p awl-platform --lib app_catalog::tests::invalid_launch_targets_return_only_fixed_error -- --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_launch_generated_shortcut -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_apps_folder_default_commands -- --ignored --exact --nocapture
```
Changed in this repair: crates/platform/src/app_catalog.rs,
crates/platform/examples/search_launch_fixture.rs, AGENTS.md,
docs/{APP_SEARCH,APP_SEARCH_DESCRIPTIONS,DECISIONS,OWNER_VERIFICATION,PROGRESS,HANDOFF}.md.
Pre-existing search changes, Cargo.lock and assets retained; no Git writes.
Suggested commit: `WIP: dispatch search launches through Shell defaults; record namespace gate failure`.

Primary API references used for the bounded implementation:
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-ishellitem-bindtohandler
- https://learn.microsoft.com/en-us/windows/win32/api/shobjidl_core/nf-shobjidl_core-icontextmenu-invokecommand
- https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-getmenudefaultitem

## Bounded launch repair continuation — frozen 2026-11-28

Owner permits up to three distinct fix attempts for this targeted failure;
unrelated acceptance failures still stop. First diagnose with boolean-only
identity comparison/normalization flags, kind/API/HRESULT/counts. Check display
transformation leakage, identity reconstruction, then Shell API per kind.
Generated packaged-style, brace-GUID desktop-style and Unicode/space/parenthesis
identities must survive actual production name handling byte-identically.
Final read-only live resolution sample >=20 and >=2 present kinds, no launches:
SHCreateItemFromParsingName succeeds for every sampled launch target, report
success/failure counts per kind. Workspace/format/generated fixture/static10s
idle0/0/CPU8/GPU8 thresholds unchanged. Fresh offline NEW release target
search-launch-identity-build, exact CMD start line in final report and handoff.

## Launch identity repair result - 2026-11-28, ready for OWNER real-launch check

Attempt1 succeeded; attempts2/3 were unnecessary. Before changing launch logic,
boolean-only diagnosis compared stored targets to each original enumerated
SIGDN_DESKTOPABSOLUTEPARSING value. All96 were byte-identical. Brace/backslash
trimming, case change, .exe stripping, trailing-character change, double escaping
and identity reconstruction flags were all false. Display-name formatting did
not leak into launch identities. No real app names/paths/AUMIDs/queries exported.

Initial diagnosis,32 enumerated items per kind:

| Kind | Stored equals enumerated | Normalization/rebuild touched | Direct SHCreateItemFromParsingName success/failure | Failure HRESULT | Original IShellItem context bind |
| --- | --- | --- | --- | --- | --- |
| Packaged-style AUMID containing ! | true | false | 0/32 | 0x80070002 | 32/32 |
| Desktop parsing identity beginning { | true | false | 0/32 | 0x80070002 | 32/32 |
| Other | true | false | 12/20 | 0x80070002 | 32/32 |

Cause within the diagnosed sample: AppsFolder child identities were being
reparsed against the desktop namespace. The stored identity is now explicitly
separated from display formatting by the production catalog_names helper.
Resolution first tries the exact string unchanged, then qualifies that lookup
as shell:AppsFolder followed by the exact child identity. It never rewrites the
stored target. SHCreateItemFromParsingName succeeds on the resolved target.
Both click and Enter use the same fixed app_catalog::launch path.

Packaged activation is attempted only for an AUMID containing !. If it does not
succeed, the resolved Shell item's registered default command is invoked. Only
after Shell dispatch fails is the owner-approved explorer.exe namespace fallback
used, with one quoted exact-identity argument. No command interpreter or typed
query is executed. Product errors are fixed generic messages. Existing APIs
suffice; no PIDL feature/dependency addition, architectural change or extra HWND.

Final sorted live sample (different enumeration order from the initial audit):

| Kind | SHCreateItemFromParsingName resolved success | Failure | Raw desktop-namespace parse failures retained in output |
| --- | --- | --- | --- |
| Packaged | 32 | 0 | 32 |
| Desktop brace | 32 | 0 | 32 |
| Other | 32 | 0 | 26 |

The distinction is explicit: raw desktop parsing still fails for relative
identities; final namespace-qualified resolution passes96/96. No Windows app was
launched by the live check. A second post-fix audit again proves96/96 exact stored
bytes and no normalization/rebuild; current default-command dispatch resolves
all those audit items. Earlier first32 default-command gate passes unchanged.

| Check | Result | Receipt |
| --- | --- | --- |
| Initial boolean-only diagnosis | PASS96, no installed launches | target/search-launch-identity-diagnosis.log |
| Generated identity tests | PASS, three requested kinds plus double-backslash case | target/search-launch-identity-generated.log |
| Mixed live target resolution | PASS96/96,32 per kind | target/search-launch-identity-attempt1.log |
| Prior default-command reproduction | PASS32/32 | target/search-launch-identity-defaults.log |
| Generated shortcut/helper actual launch | PASS, Unicode/space path and arguments preserved | target/search-launch-identity-native.log |
| Post-fix identity audit | PASS96 exact, no transforms | target/search-launch-identity-final-audit.log |
| Workspace | PASS193,0 failed,76 ignored | target/search-launch-identity-workspace.log |
| Format | PASS | target/search-launch-identity-format.log |
| Static10s search idle | PASS presents/commits0/0, stable IDs, no rebuilds/empty commits | target/search-launch-identity-idle.log |
| Fresh offline release | PASS NEW search-launch-identity-build,2m10s | target/search-launch-identity-release.log |
| CPU8/GPU8 identity | PASS byte-identical, plus pre-blur CPU8 | target/search-launch-identity-legacy/receipt.json |
| Synthetic privacy | All14 generated frames reviewed, no UI design change | target/search-launch-identity-review/motion-review.png |

Release SHA256: 5E8DF57BD9DF2619017601FD4A41AE654EB3889148F7249B9AE24729557BC5CC.
No product code changed after release. Existing unused shell_geometry::reach
warning remains. No thresholds/baselines were changed and no Git writes occurred.

Exact commands from repository root:
```cmd
cargo test --offline -p awl-platform --lib app_catalog::tests::native_launch_identity_diagnosis -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::generated_catalog_identities_are_byte_identical -- --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_mixed_launch_target_resolution -- --ignored --exact --nocapture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_apps_folder_default_commands -- --ignored --exact --nocapture
cargo build --offline -p awl-platform --example search_launch_fixture
cargo test --offline -p awl-platform --lib app_catalog::tests::native_launch_generated_shortcut -- --ignored --exact --nocapture
cargo test --offline --workspace
cargo fmt --all -- --check
cargo test --offline -p awl --bin Awl-Rust-Dev app_search_tests::app_search_native_growth_idle_preview -- --ignored --exact --nocapture
cargo build --offline --release -p awl --target-dir target/search-launch-identity-build
powershell -NoProfile -ExecutionPolicy Bypass -File tools/run-wallpaper-blur-legacy.ps1 -Binary target/search-launch-identity-build/release/Awl-Rust-Dev.exe -Output target/search-launch-identity-legacy
```
The first diagnosis ran before attempt1; the post-fix repeat uses the same command
with its output captured separately. Live commands only resolve; real installed
launches, packaged activation and Explorer fallback remain owner-run. The only
automated actual launch is the dedicated generated helper, which writes a receipt
and exits. Static scene idle is not full-shell clock-aware idle/leak certification.

Close prior Rust Awl with Ctrl+Alt+Shift+Q. **Command Prompt start line:**
```cmd
start "" ".\target\search-launch-identity-build\release\Awl-Rust-Dev.exe" --config config/awl.toml --log target/search-launch-identity-owner.log
```
Owner checks: launch installed desktop and packaged apps via click and Enter;
verify successful activation closes search, ordinary typing resumes, and failures
remain generic without leaking identity. Preserve all earlier release commands
in HANDOFF.md. No other feature/checkpoint is started; wallpaper blur remains ON HOLD.

Files changed in this repair: crates/platform/src/app_catalog.rs,
crates/platform/examples/search_launch_fixture.rs (from preceding repair stage),
AGENTS.md, docs/{APP_SEARCH,APP_SEARCH_DESCRIPTIONS,DECISIONS,OWNER_VERIFICATION,
PROGRESS,HANDOFF}.md. Earlier unrelated dirty files preserved. Suggested commit:
`Fix AppsFolder search launch identity resolution`.
