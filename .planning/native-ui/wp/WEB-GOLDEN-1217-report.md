# WEB-GOLDEN-1217 report

Cause: environment, not a code bug. core.autocrlf=true on Windows checks out
apps/web/src/golden/fixtures/real-diffs/*.diff as CRLF (git ls-files --eol: i/lf w/crlf, no .gitattributes).
diffReal.test.ts read them raw, so parseUnifiedDiff saw "\r" at line ends and the sha1 digest in all 10 snapshots differed.
Index blobs have 0 CR, so the snapshots (made on mac/Linux) are correct; no -u.

Changes:
- .gitattributes:1 (new) `apps/web/src/golden/fixtures/** text eol=lf` (fresh checkouts get LF).
- apps/web/src/golden/diffReal.test.ts:7 load() normalizes CRLF to LF (covers already-checked-out CRLF files).

Tests:
- before: diffReal.test.ts 10/10 failed.
- after: `vitest run src/golden` 18 files, 343 tests passed.

Commit message: fix(web): normalize line endings of golden diff fixtures so snapshots pass on Windows
