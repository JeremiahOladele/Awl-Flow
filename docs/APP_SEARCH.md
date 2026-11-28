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
