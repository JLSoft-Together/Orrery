import CoreGraphics

public enum Dim {}

extension Dim {
    public enum Timing {
        public static let windowButtonMs = 100
        public static let splitMs = 120
        public static let unfocusedMs = 140
        public static let colorMs = 150
        public static let unfoldMs = 180
        public static let fadeMs = 200
        public static let sheetEnterMs = 300
        public static let sheetExitMs = 200
        public static let splitDelayMs = 200
        public static let tooltipDelayMs = 600
        public static let skeletonMs = 1450

        public static func seconds(_ ms: Int) -> Double { Double(ms) / 1000 }
    }

    public enum Frame {
        public static let pad: CGFloat = 6
        public static let cardRadius: CGFloat = 8
        public static let cardLine: CGFloat = 1
        public static let titleBar: CGFloat = 36
        public static let windowButtonWidth: CGFloat = 46
        public static let windowButtonHeight: CGFloat = 36
        public static let foldPadX: CGFloat = 8
        public static let foldPadY: CGFloat = 4
        public static let foldRadius: CGFloat = 4
        public static let foldDisabled: Double = 0.45
        public static let nameText: CGFloat = 12
        public static let nameHeight: CGFloat = 24
    }

    public enum AppRail {
        public static let width: CGFloat = 40
        public static let button: CGFloat = 28
        public static let buttonRadius: CGFloat = 8
        public static let icon: CGFloat = 15
        public static let gap: CGFloat = 14
        public static let padTop: CGFloat = 8
        public static let padBottom: CGFloat = 4
        public static let idle: Double = 0.8
        public static let hover: Double = 0.06
        public static let active: Double = 0.1
        public static let lineInset: CGFloat = 10
        public static let tipGap: CGFloat = 6
        public static let peekWidth: CGFloat = 48
        public static let peekRadius: CGFloat = 14
    }

    public enum Rail {
        public static let width: CGFloat = 280
        public static let min: CGFloat = 220
        public static let max: CGFloat = 500
        public static let navPadX: CGFloat = 8
        public static let navPadY: CGFloat = 6
        public static let navGap: CGFloat = 8
        public static let navIcon: CGFloat = 16
        public static let navIdle: Double = 0.6
        public static let navHover: Double = 0.08
        public static let groupHeight: CGFloat = 32
        public static let groupPadX: CGFloat = 8
        public static let groupInk: Double = 0.8
        public static let projectRow: CGFloat = 28
        public static let projectGap: CGFloat = 6
        public static let projectIcon: CGFloat = 16
        public static let projectIconRadius: CGFloat = 4
        public static let hostRow: CGFloat = 32
        public static let hostRadius: CGFloat = 8
        public static let indent: CGFloat = 10
        public static let basePad: CGFloat = 10
        public static let cardMargin: CGFloat = 4
        public static let cardRadius: CGFloat = 10
        public static let cardPadRight: CGFloat = 6
        public static let cardPadY: CGFloat = 6
        public static let cardPadYSolo: CGFloat = 8
        public static let cardTitleText: CGFloat = 13
        public static let cardMetaText: CGFloat = 11
        public static let cardNoteText: CGFloat = 10
        public static let statusSlot: CGFloat = 20
        public static let statusIcon: CGFloat = 13
        public static let agentRow: CGFloat = 24
        public static let agentPadX: CGFloat = 4
        public static let agentRadius: CGFloat = 6
        public static let agentGap: CGFloat = 4
        public static let footPadX: CGFloat = 8
        public static let footPadY: CGFloat = 6
        public static let scrollLane: CGFloat = 8
    }

    public enum Tint {
        public static let hoverLight: Double = 0.045
        public static let hoverDark: Double = 0.055
        public static let selectedLight: Double = 0.075
        public static let selectedDark: Double = 0.09
        public static let tabHoverLight: Double = 0.05
        public static let tabHoverDark: Double = 0.06
        public static let menuHoverLight: Double = 0.08
        public static let menuHoverDark: Double = 0.14
        public static let disabled: Double = 0.5

        public static func hover(dark: Bool) -> Double { dark ? hoverDark : hoverLight }
        public static func selected(dark: Bool) -> Double { dark ? selectedDark : selectedLight }
        public static func tabHover(dark: Bool) -> Double { dark ? tabHoverDark : tabHoverLight }
        public static func menuHover(dark: Bool) -> Double { dark ? menuHoverDark : menuHoverLight }
    }

    public enum AgentMark {
        public static let box: CGFloat = 10
        public static let boxLarge: CGFloat = 12
        public static let stroke: CGFloat = 1.5
        public static let strokeLarge: CGFloat = 1.75
        public static let track: Double = 0.25
        public static let steps = 12
        public static let done: Double = 0.75
        public static let idle: Double = 0.6
        public static let idleStroke: CGFloat = 1
        public static let errorDot: CGFloat = 6
        public static let errorDotLarge: CGFloat = 8
    }

    public enum Tabs {
        public static let stripHeight: CGFloat = 36
        public static let stripPad: CGFloat = 6
        public static let stripGap: CGFloat = 6
        public static let height: CGFloat = 26
        public static let radius: CGFloat = 8
        public static let padX: CGFloat = 8
        public static let text: CGFloat = 12
        public static let line: CGFloat = 16
        public static let min: CGFloat = 88
        public static let max: CGFloat = 220
        public static let unfocusedInk: Double = 0.82
        public static let dropLine: CGFloat = 2
        public static let close: CGFloat = 16
        public static let closeRadius: CGFloat = 6
        public static let closeIcon: CGFloat = 12
        public static let add: CGFloat = 26
        public static let addIcon: CGFloat = 14
        public static let dividerInset: CGFloat = 6
        public static let fadeEdge: CGFloat = 24
        public static let scrollHeight: CGFloat = 3
        public static let scrollHeightHover: CGFloat = 4
    }

    public enum Panes {
        public static let splitLine: CGFloat = 1
        public static let splitHit: CGFloat = 7
        public static let splitHoverWidth: CGFloat = 10
        public static let splitHoverRadius: CGFloat = 4
        public static let splitHoverFill: Double = 0.06
        public static let splitDragFill: Double = 0.14
        public static let splitMark: CGFloat = 2
        public static let termSplit: CGFloat = 3
        public static let unfocused: Double = 0.9
    }

    public enum PaneHead {
        public static let height: CGFloat = 24
        public static let padLeft: CGFloat = 4
        public static let padRight: CGFloat = 8
        public static let text: CGFloat = 11
        public static let badgeHeight: CGFloat = 16
        public static let badgePadX: CGFloat = 6
        public static let badgeText: CGFloat = 10
        public static let renameFill: Double = 0.04
        public static let termPad: CGFloat = 4
    }

    public enum StatusBar {
        public static let height: CGFloat = 24
        public static let padX: CGFloat = 14
        public static let gap: CGFloat = 16
        public static let text: CGFloat = 12
        public static let quotaText: CGFloat = 11
        public static let quotaGap: CGFloat = 12
        public static let quotaMeterWidth: CGFloat = 48
        public static let quotaMeterHeight: CGFloat = 6
        public static let button: CGFloat = 20
        public static let buttonRadius: CGFloat = 4
        public static let detailWidth: CGFloat = 440
    }

    public enum SideRight {
        public static let width: CGFloat = 350
        public static let min: CGFloat = 220
        public static let stripWidth: CGFloat = 40
        public static let headHeight: CGFloat = 36
        public static let headText: CGFloat = 11
        public static let tab: CGFloat = 28
        public static let tabRadius: CGFloat = 8
        public static let tabIcon: CGFloat = 14
        public static let tabText: CGFloat = 12
        public static let tabPadX: CGFloat = 8
        public static let tabGap: CGFloat = 6
        public static let dot: CGFloat = 7
        public static let dotLine: CGFloat = 1
        public static let mainMin: CGFloat = 320
        public static let max: CGFloat = 1200
        public static let labelsMin: CGFloat = 300
    }

    public enum Changes {
        public static let barPadX: CGFloat = 12
        public static let barPadTop: CGFloat = 6
        public static let barPadBottom: CGFloat = 4
        public static let barButton: CGFloat = 28
        public static let barIcon: CGFloat = 14
        public static let scopeHeight: CGFloat = 34
        public static let scopePadX: CGFloat = 12
        public static let groupPadTop: CGFloat = 12
        public static let groupHeight: CGFloat = 24
        public static let groupInk: Double = 0.7
        public static let groupIcon: CGFloat = 14
        public static let row: CGFloat = 24
        public static let rowPadY: CGFloat = 4
        public static let rowPadRight: CGFloat = 12
        public static let rowGap: CGFloat = 4
        public static let rowText: CGFloat = 12
        public static let rowIcon: CGFloat = 14
        public static let dirText: CGFloat = 11
        public static let markWidth: CGFloat = 16
        public static let markText: CGFloat = 10
        public static let indent: CGFloat = 12
        public static let fileIndent: CGFloat = 20
        public static let dirIndent: CGFloat = 8
        public static let hover: Double = 0.4
        public static let selected: Double = 0.6
        public static let commitMinHeight: CGFloat = 56
        public static let commitRadius: CGFloat = 8
        public static let commitPadX: CGFloat = 8
        public static let commitPadY: CGFloat = 6
        public static let commitMarginX: CGFloat = 12
        public static let commitMarginBottom: CGFloat = 8
        public static let emptyPadX: CGFloat = 16
        public static let emptyPadY: CGFloat = 24
    }

    public enum DiffTint {
        public static let addedLight: Double = 0.13
        public static let addedDark: Double = 0.16
        public static let removedLight: Double = 0.11
        public static let removedDark: Double = 0.18
        public static let addedGutterLight: Double = 0.26
        public static let addedGutterDark: Double = 0.30
        public static let removedGutterLight: Double = 0.22
        public static let removedGutterDark: Double = 0.32
        public static let wordLight: Double = 0.15
        public static let wordDark: Double = 0.20
        public static let noteSelect: Double = 0.38
        public static let noteGutter: Double = 0.26
        public static let noteBar: CGFloat = 3
        public static let noteCardMax: CGFloat = 420
    }

    public enum GitLog {
        public static let row: CGFloat = 24
        public static let lane: CGFloat = 11
        public static let curve: CGFloat = 5
        public static let stroke: CGFloat = 1.5
        public static let node: CGFloat = 3.5
        public static let head: CGFloat = 6.5
        public static let headDot: CGFloat = 1.5
        public static let merge: CGFloat = 4.5
        public static let mergeHole: CGFloat = 2
        public static let colors = 5
        public static let filePadY: CGFloat = 4
        public static let filePadLeft: CGFloat = 36
        public static let filePadRight: CGFloat = 12
        public static let fileText: CGFloat = 12
        public static let fileIcon: CGFloat = 14
        public static let statText: CGFloat = 11
        public static let fileFill: Double = 0.2
        public static let menuWidth: CGFloat = 224
    }

    public enum Files {
        public static let barHeight: CGFloat = 28
        public static let barPadX: CGFloat = 8
        public static let barGap: CGFloat = 6
        public static let barIcon: CGFloat = 12
        public static let row: CGFloat = 26
        public static let rowRadius: CGFloat = 6
        public static let rowPadX: CGFloat = 8
        public static let rowGap: CGFloat = 4
        public static let rowText: CGFloat = 12
        public static let rowIcon: CGFloat = 12
        public static let markText: CGFloat = 10
        public static let findFileRow: CGFloat = 24
        public static let findHitRow: CGFloat = 28
        public static let findLineRow: CGFloat = 20
        public static let loading: CGFloat = 16
        public static let noteText: CGFloat = 11
        public static let headMinHeight: CGFloat = 32
        public static let headPadX: CGFloat = 14
        public static let headPadY: CGFloat = 3
        public static let selectedDark: Double = 0.7
    }
}
