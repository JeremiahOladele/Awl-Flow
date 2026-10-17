# Privacy audit before B2 evidence

2026-10-13. Independent input/performance reviewer; no UI automation or new screenshot capture performed.

Status: REVIEW COMPLETE; flagged removals/crops require root action and final recheck before committing.

Reviewed all 56 JPEG captures in the initial filesystem inventory, including both accepted 1a DPI runs, B1 input captures and final-build captures. Each was viewed in a labelled four-image contact sheet outside versioned evidence. Reviewed all 5,017 PNGs, including ignored candidate artifacts, in numbered 100-image sheets outside versioned evidence. Every PNG contains only border geometry, transparent/solid coverage, checker previews or geometric pixel differences. Generator source and native readback provenance confirm these are offscreen outputs, with no desktop/window capture API involved. Image counts include untracked/ignored files; `rg --files` initially reported fewer and was not used as the final inventory.

## Required removals

- `docs/evidence/b1/input/24-explorer-double-click-folder-0.jpg`
- `docs/evidence/b1/input/25-explorer-pointer-address-0.jpg`

These composite captures expose unrelated Codex project/chat titles behind the test windows. App-only `-1` captures preserve the useful Explorer evidence.

- `docs/evidence/b1/input/21-unfocused-notepad-control-0.jpg`
- `docs/evidence/b1/input/21-unfocused-notepad-control-1.jpg`

These show an unrelated personal folder rather than a dedicated test directory. Owner-reported unaided first-click evidence now supersedes the assisted control capture.

## Required crops or removals

- `docs/evidence/b1/input/24-explorer-double-click-folder-1.jpg`
- `docs/evidence/b1/input/25-explorer-pointer-address-1.jpg`
- `docs/evidence/phase1a/gui-100pct/11-explorer-double-click-folder.jpg`
- `docs/evidence/phase1a/gui-125pct/11-explorer-double-click-folder.jpg`

Keep the test folder title/address and central test file listing; remove the navigation sidebar, personal/account locations and unrelated detail paths. A crop changes screenshot coordinates and must be marked as privacy cropped; original action coordinates remain historical raw metadata, not coordinates in the crop.

Other captures show dedicated test text, Awl project filenames and normal Notepad menus only. No chats, browser content, personal accounts or unrelated document contents were observed. Prior images had already been committed; deleting/cropping the current tree does not erase previous Git objects. Do not rewrite history without a separate owner instruction.

The contact sheets live under ignored `target/privacy-review` and must not be committed. Root receives only this file list/report, never personal thumbnails. This audit covers the initial inventory only; all new B2 images require fresh review before a commit.

## Root removal verification

Root deleted all8flagged JPEGs, including the4Explorer sidebar images rather than cropping them. Their Markdown photo links now state privacy removal. Filesystem recheck confirms all8absent and48JPEGs remain from the initially reviewed56; allremaining images were reviewed as dedicated test content by the independent audit. Original5,017PNG geometric outputs are unchanged. NewB2PNG fixtures are original-script offscreen shapes only; root reviewed generator provenance, no screen capture involved. Initial agent later hit usage limit, so this removal verification is root-authored rather than a second independent pass. No history rewrite performed.

## Independent follow-up, 2026-10-14

Confirmed all eight flagged legacy JPEG paths are absent. The remaining 48 pre-B2 JPEGs are the already reviewed dedicated Notepad captures; no additional legacy images appeared. Removal is complete in the current filesystem. The unchanged original PNG review remains applicable; previously committed Git objects are not rewritten.

Independently reviewed all 13 new B2 input JPEGs (01-maximize through 13-fullscreen-exit, including the two fullscreen captures). Privacy PASS: dedicated Notepad test text and separate blank about:blank InPrivate browser only. No personal chats/accounts visible. This supersedes the earlier root-only removal verification limitation for the filesystem state. New B2 generated image outputs use the original-script/reference and native offscreen field-renderer path; no screenshot-capture provenance is claimed for them. Final commit must include a fresh inventory check for images added after this review.

## Independent follow-up, 2026-10-16

Directly inspected `b2/input/15-native-f11-restored.jpg`, `16-oct16-exclusive-restored.jpg`, and `17-oct16-maximized-edge-input.jpg`. Privacy PASS: dedicated fixture title, plain rendered fill or dedicated native edit-control instructions and test marker only. No personal account, chat, browser page or unrelated document is visible. This covers these three added JPEGs only; subsequent captures require the same review before committing.

October 16 added image 18 (`b2/input/18-oct16-post-explorer-restart-restored.jpg`) was directly inspected independently: dedicated native-fixture instructions and test marker only, privacy PASS. No personal content visible.

## October 16 full B2 image inventory review

Independently inspected all ten contact-sheet pages, page-00 through page-09, from the fixed 947-image inventory in `oct16-reviewed-images.json` (17 JPEGs and 930 PNGs). All JPEGs are dedicated Notepad/native-fixture or fresh blank InPrivate test windows already individually reviewed; all PNGs show generated frame/corner coverage, checker previews, reference masks or difference fields. No personal chat, account or unrelated document is visible. Privacy PASS for these exact paths and SHA-256 hashes. This is a privacy/content review, not a visual-correctness PASS.

The sheets and generation script are under ignored `target/privacy-review/b2-oct16` and must not be committed. The visual matrix was still producing files while this fixed inventory was made; any image absent from the manifest, or whose hash changes afterward, requires review before staging. Prior B1/1a image audit/removal remains recorded above. Current source text and numeric evidence may be staged separately from unfinished visual PNGs; retain failed-case metrics and report their failure without publishing an incomplete matrix as PASS.

## Independent final B2 privacy review, 2026-10-17

Privacy PASS for the exact 4,599 image paths and SHA-256 hashes recorded in `oct17-reviewed-images.json` (4,582 PNGs and 17 JPEGs). Compared this complete filesystem inventory, including ignored candidates, against the October 16 manifest: 947 images are unchanged; 3,652 PNGs were added or changed; no JPEG was added or changed. The 17 JPEGs remain covered by the earlier individual and contact-sheet reviews. Numbered input action 08 produced metadata only, so the action numbering through 18 does not imply 18 JPEG files.

Independently inspected all 39 labelled delta contact sheets, page-00 through page-38, covering every one of those 3,652 added/changed PNGs. They contain only generated native/reference frame shapes, corner and window-bite crops, checker previews, alpha masks and geometric difference fields. No personal chats, accounts, unrelated documents or desktop captures appear. A post-review hash and path recheck found zero changed files and zero unreviewed additions. Manifest SHA-256: `b3236a00727c46624d4f513ef4fde86b8fc0361eaf966281b352721c55e3a48e`.

The review script and sheets are kept under ignored `target/privacy-review/b2-final`; do not commit them. This PASS concerns privacy/content only. It does not approve visual correctness or supersede the retained 69/84 PASS, 15/84 FAIL visual-matrix result. Prior legacy B1/1a reviews and removals remain applicable. Any later image addition or hash change requires another review before committing.
