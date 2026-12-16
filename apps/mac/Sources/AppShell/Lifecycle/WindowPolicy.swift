import Foundation

enum CloseAction: Equatable, Sendable {
    case hide
    case close
}

enum ReopenAction: Equatable, Sendable {
    case showMain
    case none
}

enum WindowPolicy {
    static func close(isMain: Bool) -> CloseAction {
        isMain ? .hide : .close
    }

    static func reopen(hasVisibleWindows: Bool) -> ReopenAction {
        hasVisibleWindows ? .none : .showMain
    }

    static func terminateAfterLastWindowClosed() -> Bool { false }

    static func showOnLaunch(args: [String]) -> Bool {
        !args.contains("--hidden")
    }

    static func visible(occluded: Bool, hidden: Bool) -> Bool {
        !occluded && !hidden
    }
}
