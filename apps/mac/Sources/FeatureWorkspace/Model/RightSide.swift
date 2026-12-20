import Foundation
import CoreGraphics
import Observation
import OrreryUI

public enum RightSideTab: String, Sendable, CaseIterable, Identifiable {
    case changes, files, log

    public var id: String { rawValue }

    public var source: PaneSource {
        switch self {
        case .changes: .changes
        case .files: .files
        case .log: .log
        }
    }

    public var icon: Icon {
        switch self {
        case .changes: .diff
        case .files: .folder
        case .log: .branch
        }
    }

    public var titleKey: String { "side.tab.\(rawValue)" }
}

public enum RightSideFit {
    public static func clamp(_ width: CGFloat, room: CGFloat?) -> CGFloat {
        var top = Dim.SideRight.max
        if let room { top = min(top, room - Dim.SideRight.mainMin) }
        return max(Dim.SideRight.min, min(width, top))
    }

    public static func shown(open: Bool, width: CGFloat, room: CGFloat?) -> CGFloat? {
        guard open else { return nil }
        guard let room else { return clamp(width, room: nil) }
        let free = room - Dim.SideRight.mainMin
        guard free >= Dim.SideRight.min else { return nil }
        return max(Dim.SideRight.min, min(width, free, Dim.SideRight.max))
    }

    public static func labels(_ width: CGFloat) -> Bool { width >= Dim.SideRight.labelsMin }
}

@MainActor
@Observable
public final class RightSideModel {
    public static let openKey = "ccm.workspace.rightSide.open"
    public static let tabKey = "ccm.workspace.rightSide.tab"
    public static let widthKey = "ccm.workspace.rightSide.width"

    public private(set) var open: Bool
    public private(set) var tab: RightSideTab
    public private(set) var width: CGFloat
    public var room: CGFloat?
    @ObservationIgnored let defaults: UserDefaults

    public init(defaults: UserDefaults = .standard) {
        self.defaults = defaults
        open = defaults.string(forKey: Self.openKey) == "1"
        tab = defaults.string(forKey: Self.tabKey).flatMap(RightSideTab.init(rawValue:)) ?? .changes
        let saved = (defaults.object(forKey: Self.widthKey) as? Double).flatMap { $0.isFinite ? CGFloat($0) : nil }
        width = RightSideFit.clamp(saved ?? Dim.SideRight.width, room: nil)
    }

    public var shownWidth: CGFloat? { RightSideFit.shown(open: open, width: width, room: room) }

    public func toggle() { setOpen(!open) }

    public func setOpen(_ on: Bool) {
        guard on != open else { return }
        open = on
        defaults.set(on ? "1" : "0", forKey: Self.openKey)
    }

    public func select(_ next: RightSideTab) {
        if next != tab {
            tab = next
            defaults.set(next.rawValue, forKey: Self.tabKey)
        }
        setOpen(true)
    }

    public func resize(by delta: CGFloat) { setWidth(width + delta) }

    public func resetWidth() { setWidth(Dim.SideRight.width) }

    public func setWidth(_ w: CGFloat) {
        let next = RightSideFit.clamp(w, room: room)
        guard abs(next - width) >= 0.5 else { return }
        width = next
        defaults.set(Double(next), forKey: Self.widthKey)
    }
}
