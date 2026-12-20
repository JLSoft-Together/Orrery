import CoreGraphics
import OrreryUI

public enum PaneFocusDim {
    public static func isTerminal(_ tab: PaneTab) -> Bool {
        switch tab.source {
        case .session, .shell: tab.mode == .terminal
        case .changes, .files, .log: false
        }
    }

    public static func dimmed(tab: PaneTab, focused: Bool, shownGroups: Int, zoomed: Bool, hasFocusedGroup: Bool) -> Bool {
        guard !zoomed, hasFocusedGroup else { return false }
        return opacity(tab: tab, focused: focused, groups: shownGroups) < 1
    }

    public static func veilAlpha() -> Double { 1 - Dim.Panes.unfocused }

    public static func opacity(tab: PaneTab, focused: Bool, groups: Int) -> Double {
        guard groups > 1, !focused, isTerminal(tab) else { return 1 }
        return Dim.Panes.unfocused
    }
}
