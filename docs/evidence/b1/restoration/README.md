# Accepted 1a restoration

Restored exact source/config/build/tools paths from 33934b0436a27dbce06a8f1605cf7342152867db before any product modifications. git diff --exit-code against that commit for those paths exited0.
cargo test --workspace: PASS,3 geometry tests; cargo build --release: PASS. Raw outputs alongside this report.
Fresh release Awl.exe SHA256: 0FBACACC4A589F188CBB6EDCD5AB47D9A630B07CD9C3753964FB70AE50BBD464. Not claimed byte-identical to old build.
No baseline process was launched or WPF settings/logs touched.

History audit: seven reachable commits through B0, only accepted1a product implementation. Reflogs show same chain. git fsck lists unreachable snapshots/assets/logs; inspected code-bearing root snapshots differ only by earlier1a main logging behavior (cwd log vs LOCALAPPDATA/log parent creation). Partial docs/design trees have no product implementation. No recoverable alternate border implementation found; absence of uncommitted deleted code cannot establish it never existed. Competing BORDER_SYSTEM archived as superseded/unverified; not restored as code.
