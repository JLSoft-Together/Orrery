# Third-party notices

Orrery Remote (Android) includes code and assets from the projects below.

## Termux terminal-emulator (Apache License 2.0)

`app/src/main/kotlin/dev/ccm/orrery/remote/feature/terminal/engine/` is a Kotlin port of parts of the
`terminal-emulator` library of Termux (`TerminalEmulator`, `TerminalBuffer`, `TerminalRow`, `TextStyle`,
`WcWidth`, `TerminalColorScheme`), modified: PTY, JNI, process, mouse output, device reports, sixel and
image support removed; damage tracking, row versions, a column index cache and an ASCII fast path added;
UTF-8, CSI, ESC, SGR, DECSET, scroll region, alternate screen and scrollback logic kept.

- Source: https://github.com/termux/termux-app/tree/master/terminal-emulator
- License: Apache License, Version 2.0. The `termux-app` repository is GPLv3, with an explicit exception in
  its `LICENSE.md` for the `terminal-emulator` and `terminal-view` libraries, which are Apache 2.0 because
  they derive from Jack Palevich's Android Terminal Emulator.
- Copyright (c) 2005-2008, The Android Open Source Project (NOTICE of
  https://github.com/jackpal/Android-Terminal-Emulator, Jack Palevich and contributors)
- Copyright Fredrik Fornwall and Termux contributors (https://github.com/termux/termux-app); the Termux
  source files carry no per-file copyright header.
- `WcWidth` tables derive from https://github.com/jquast/wcwidth (MIT License, Copyright (c) 2014 Jeff Quast),
  itself based on Markus Kuhn's `wcwidth.c` (public domain).

Licensed under the Apache License, Version 2.0 (the "License"); you may not use these files except in
compliance with the License. You may obtain a copy of the License at

    http://www.apache.org/licenses/LICENSE-2.0

Unless required by applicable law or agreed to in writing, software distributed under the License is
distributed on an "AS IS" BASIS, WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
See the License for the specific language governing permissions and limitations under the License.

## Cascadia Mono (SIL Open Font License 1.1)

`app/src/main/res/font/cascadia_mono_terminal.ttf` is a subset of Cascadia Mono 2102.025 (weight pinned to
400; Latin, Vietnamese, punctuation, arrows, box drawing, block elements, braille), copied from
`apps/mobile/assets/fonts/CascadiaMono-Terminal.ttf`.

- Copyright (c) 2019 Microsoft Corporation.
- Source: https://github.com/microsoft/cascadia-code
- License: SIL Open Font License, Version 1.1 (https://scripts.sil.org/OFL). Full text in
  `apps/mobile/assets/fonts/LICENSES.txt`.

## Noto Sans Symbols, Noto Sans Symbols 2 (SIL Open Font License 1.1)

`app/src/main/res/font/noto_sans_symbols_terminal.ttf` and `noto_sans_symbols2_terminal.ttf` are subsets (glyph
outlines untouched) copied from `apps/mobile/assets/fonts/NotoSansSymbols-Terminal.ttf` and
`NotoSansSymbols2-Terminal.ttf`, used as terminal fallback fonts.

- Copyright 2022 The Noto Project Authors (https://github.com/notofonts/symbols).
- License: SIL Open Font License, Version 1.1. Full text in `apps/mobile/assets/fonts/LICENSES.txt`.
