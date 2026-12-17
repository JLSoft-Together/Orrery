import { createHash } from 'node:crypto'
import { readFileSync } from 'node:fs'
import { join } from 'node:path'
import { describe, expect, it } from 'vitest'
import { parseUnifiedDiff, type DiffFile } from '../features/git/lib/diff'

const load = (name: string): string => readFileSync(join(process.cwd(), 'src/golden/fixtures/real-diffs', `${name}.diff`), 'utf8').replace(/\r\n/g, '\n')

const summary = (files: DiffFile[]) => ({
  digest: createHash('sha1').update(JSON.stringify(files)).digest('hex').slice(0, 12),
  files: files.map((f) => ({ path: f.path, oldPath: f.oldPath, binary: f.binary, isNew: f.isNew, isDeleted: f.isDeleted, isRename: f.isRename, hunks: f.hunks.length, added: f.added, removed: f.removed })),
})

describe('parseUnifiedDiff on real commits of this repo', () => {
  it('parses a commit with a rename', () => {
    expect(summary(parseUnifiedDiff(load('01-dc7edcab')))).toMatchInlineSnapshot(`
      {
        "digest": "028e41ef1452",
        "files": [
          {
            "added": 100,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": true,
            "isRename": false,
            "oldPath": null,
            "path": ".planning/HANDOFF-2026-12-15-2230.md",
            "removed": 0,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/PROGRESS.md",
            "path": ".planning/PROGRESS.md",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": false,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": true,
            "oldPath": ".planning/HANDOFF-2026-12-15-2151.md",
            "path": ".planning/archive/HANDOFF-2026-12-15-2151.md",
            "removed": 0,
          },
        ],
      }
    `)
  })
  it('parses a commit that deletes files', () => {
    expect(summary(parseUnifiedDiff(load('02-c71e51bf')))).toMatchInlineSnapshot(`
      {
        "digest": "702c9d7f859d",
        "files": [
          {
            "added": 55,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": true,
            "isRename": false,
            "oldPath": null,
            "path": ".planning/RELEASE-4.0.10.md",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": false,
            "hunks": 1,
            "isDeleted": true,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/RELEASE-next.md",
            "path": ".planning/RELEASE-next.md",
            "removed": 51,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/shell/package.json",
            "path": "apps/shell/package.json",
            "removed": 1,
          },
          {
            "added": 24,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/web/src/features/update/lib/changelog.ts",
            "path": "apps/web/src/features/update/lib/changelog.ts",
            "removed": 0,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "package-lock.json",
            "path": "package-lock.json",
            "removed": 1,
          },
        ],
      }
    `)
  })
  it('parses a commit that adds files', () => {
    expect(summary(parseUnifiedDiff(load('03-aef6e5ea')))).toMatchInlineSnapshot(`
      {
        "digest": "1146299df5ee",
        "files": [
          {
            "added": 37,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": true,
            "isRename": false,
            "oldPath": null,
            "path": ".planning/HANDOFF-2026-12-16-0700.md",
            "removed": 0,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/PROGRESS.md",
            "path": ".planning/PROGRESS.md",
            "removed": 0,
          },
        ],
      }
    `)
  })
  it('parses a commit with binary files', () => {
    expect(summary(parseUnifiedDiff(load('04-ea5dd5f4')))).toMatchInlineSnapshot(`
      {
        "digest": "4e59ac3d70c5",
        "files": [
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": true,
            "isRename": false,
            "oldPath": null,
            "path": "spikes/native/.gitattributes",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/01-plain.bin",
            "path": "spikes/native/s2-term-mac/fixtures/01-plain.bin",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/02-sgr.bin",
            "path": "spikes/native/s2-term-mac/fixtures/02-sgr.bin",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/04-wrap.bin",
            "path": "spikes/native/s2-term-mac/fixtures/04-wrap.bin",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/05-scroll.bin",
            "path": "spikes/native/s2-term-mac/fixtures/05-scroll.bin",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/06-erase.bin",
            "path": "spikes/native/s2-term-mac/fixtures/06-erase.bin",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/07-region.bin",
            "path": "spikes/native/s2-term-mac/fixtures/07-region.bin",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/08-altscreen.bin",
            "path": "spikes/native/s2-term-mac/fixtures/08-altscreen.bin",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/09-wide.bin",
            "path": "spikes/native/s2-term-mac/fixtures/09-wide.bin",
            "removed": 0,
          },
          {
            "added": 0,
            "binary": true,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "spikes/native/s2-term-mac/fixtures/10-insdel.bin",
            "path": "spikes/native/s2-term-mac/fixtures/10-insdel.bin",
            "removed": 0,
          },
        ],
      }
    `)
  })
  it('parses a commit with a missing newline at the end of a file', () => {
    expect(summary(parseUnifiedDiff(load('05-466dbbf6')))).toMatchInlineSnapshot(`
      {
        "digest": "dc44117a7430",
        "files": [
          {
            "added": 8,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/PROGRESS.md",
            "path": ".planning/PROGRESS.md",
            "removed": 0,
          },
          {
            "added": 28,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/pipeline.json",
            "path": ".planning/pipeline.json",
            "removed": 16,
          },
        ],
      }
    `)
  })
  it('parses a commit with a file mode change', () => {
    expect(summary(parseUnifiedDiff(load('06-d854784d')))).toMatchInlineSnapshot(`
      {
        "digest": "08f98af3b5bf",
        "files": [
          {
            "added": 55,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/RELEASE-4.0.0.md",
            "path": ".planning/RELEASE-4.0.0.md",
            "removed": 47,
          },
          {
            "added": 0,
            "binary": false,
            "hunks": 0,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/mobile/rust_builder/cargokit/run_build_tool.sh",
            "path": "apps/mobile/rust_builder/cargokit/run_build_tool.sh",
            "removed": 0,
          },
        ],
      }
    `)
  })
  it('parses a commit with non ASCII text across many hunks', () => {
    expect(summary(parseUnifiedDiff(load('07-3efecc65')))).toMatchInlineSnapshot(`
      {
        "digest": "1b3e9138dae2",
        "files": [
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/PLAN-mobile-compose.md",
            "path": ".planning/PLAN-mobile-compose.md",
            "removed": 1,
          },
          {
            "added": 22,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": true,
            "isRename": false,
            "oldPath": null,
            "path": ".planning/mobile-compose/WP-G6-report.md",
            "removed": 0,
          },
          {
            "added": 29,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": true,
            "isRename": false,
            "oldPath": null,
            "path": "apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/core/kit/CalmBanner.kt",
            "removed": 0,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/home/domain/HomeModel.kt",
            "path": "apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/home/domain/HomeModel.kt",
            "removed": 1,
          },
          {
            "added": 2,
            "binary": false,
            "hunks": 2,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/queue/ui/QueueScreen.kt",
            "path": "apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/queue/ui/QueueScreen.kt",
            "removed": 2,
          },
          {
            "added": 2,
            "binary": false,
            "hunks": 2,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/terminal/ui/TerminalPaneScreen.kt",
            "path": "apps/android/app/src/main/kotlin/dev/ccm/orrery/remote/feature/terminal/ui/TerminalPaneScreen.kt",
            "removed": 3,
          },
          {
            "added": 102,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": true,
            "isRename": false,
            "oldPath": null,
            "path": "apps/android/app/src/test/kotlin/dev/ccm/orrery/remote/core/kit/CalmBannerTest.kt",
            "removed": 0,
          },
          {
            "added": 13,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/android/app/src/test/kotlin/dev/ccm/orrery/remote/feature/home/domain/HomeDomainTest.kt",
            "path": "apps/android/app/src/test/kotlin/dev/ccm/orrery/remote/feature/home/domain/HomeDomainTest.kt",
            "removed": 0,
          },
        ],
      }
    `)
  })
  it('parses a multi file commit with eight hunks', () => {
    expect(summary(parseUnifiedDiff(load('08-4ddbfa25')))).toMatchInlineSnapshot(`
      {
        "digest": "949ca69a3217",
        "files": [
          {
            "added": 6,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/native-ui/wp/MAC-VIEWS-report.md",
            "path": ".planning/native-ui/wp/MAC-VIEWS-report.md",
            "removed": 0,
          },
          {
            "added": 3,
            "binary": false,
            "hunks": 2,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/win/src/boot/single.rs",
            "path": "apps/win/src/boot/single.rs",
            "removed": 3,
          },
          {
            "added": 4,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/win/src/ui/i18n.rs",
            "path": "apps/win/src/ui/i18n.rs",
            "removed": 3,
          },
          {
            "added": 2,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/win/src/vm/prompts.rs",
            "path": "apps/win/src/vm/prompts.rs",
            "removed": 2,
          },
          {
            "added": 4,
            "binary": false,
            "hunks": 2,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/win/src/window/gallery.rs",
            "path": "apps/win/src/window/gallery.rs",
            "removed": 2,
          },
          {
            "added": 4,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "scripts/lint-ui-strings.mjs",
            "path": "scripts/lint-ui-strings.mjs",
            "removed": 1,
          },
        ],
      }
    `)
  })
  it('parses a multi file commit with ten hunks', () => {
    expect(summary(parseUnifiedDiff(load('09-519b1812')))).toMatchInlineSnapshot(`
      {
        "digest": "7fe167181962",
        "files": [
          {
            "added": 2,
            "binary": false,
            "hunks": 3,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".code_index/_meta.md",
            "path": ".code_index/_meta.md",
            "removed": 2,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".code_index/term-proto.md",
            "path": ".code_index/term-proto.md",
            "removed": 1,
          },
          {
            "added": 5,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": ".planning/native-ui/wp/WP-03.5-report.md",
            "path": ".planning/native-ui/wp/WP-03.5-report.md",
            "removed": 0,
          },
          {
            "added": 4,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/core/crates/term-core/tests/golden_marks.rs",
            "path": "apps/core/crates/term-core/tests/golden_marks.rs",
            "removed": 8,
          },
          {
            "added": 41,
            "binary": false,
            "hunks": 4,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/core/crates/term-proto/src/osc_parse.rs",
            "path": "apps/core/crates/term-proto/src/osc_parse.rs",
            "removed": 14,
          },
        ],
      }
    `)
  })
  it('parses a multi file commit across seven files', () => {
    expect(summary(parseUnifiedDiff(load('10-60eb5675')))).toMatchInlineSnapshot(`
      {
        "digest": "45e796b7a7d1",
        "files": [
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/core/crates/core-vm/tests/golden/usage/computes-cache-hit-rate-and-change--cachehitrate@America-Los-Angeles.json",
            "path": "apps/core/crates/core-vm/tests/golden/usage/computes-cache-hit-rate-and-change--cachehitrate@America-Los-Angeles.json",
            "removed": 1,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/core/crates/core-vm/tests/golden/usage/computes-cache-hit-rate-and-change--cachehitrate@Asia-Ho-Chi-Minh.json",
            "path": "apps/core/crates/core-vm/tests/golden/usage/computes-cache-hit-rate-and-change--cachehitrate@Asia-Ho-Chi-Minh.json",
            "removed": 1,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/core/crates/core-vm/tests/golden/usage/computes-cache-hit-rate-and-change--change@America-Los-Angeles.json",
            "path": "apps/core/crates/core-vm/tests/golden/usage/computes-cache-hit-rate-and-change--change@America-Los-Angeles.json",
            "removed": 1,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/core/crates/core-vm/tests/golden/usage/computes-cache-hit-rate-and-change--change@Asia-Ho-Chi-Minh.json",
            "path": "apps/core/crates/core-vm/tests/golden/usage/computes-cache-hit-rate-and-change--change@Asia-Ho-Chi-Minh.json",
            "removed": 1,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/core/crates/core-vm/tests/golden/usage/lists-every-project-with-drive-days-and-models-ignoring-the-project-filter@America-Los-Angeles.json",
            "path": "apps/core/crates/core-vm/tests/golden/usage/lists-every-project-with-drive-days-and-models-ignoring-the-project-filter@America-Los-Angeles.json",
            "removed": 1,
          },
          {
            "added": 1,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/core/crates/core-vm/tests/golden/usage/lists-every-project-with-drive-days-and-models-ignoring-the-project-filter@Asia-Ho-Chi-Minh.json",
            "path": "apps/core/crates/core-vm/tests/golden/usage/lists-every-project-with-drive-days-and-models-ignoring-the-project-filter@Asia-Ho-Chi-Minh.json",
            "removed": 1,
          },
          {
            "added": 7,
            "binary": false,
            "hunks": 1,
            "isDeleted": false,
            "isNew": false,
            "isRename": false,
            "oldPath": "apps/web/src/features/usage/stores/usage.test.ts",
            "path": "apps/web/src/features/usage/stores/usage.test.ts",
            "removed": 2,
          },
        ],
      }
    `)
  })
})
