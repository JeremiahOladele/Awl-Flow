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
