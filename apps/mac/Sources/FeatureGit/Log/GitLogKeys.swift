import AppKit
import SwiftUI
import OrreryUI

public enum LogKeyAction: Sendable, Equatable {
    case stepBlock(Int), stepFile(Int), stepCommit(Int), moveRow(Int), closeFull
}

public struct LogKeyContext: Sendable, Equatable {
    public var diffOpen: Bool
    public var diffFull: Bool
    public var typing: Bool
    public var inTable: Bool

    public init(diffOpen: Bool, diffFull: Bool, typing: Bool, inTable: Bool) {
        self.diffOpen = diffOpen
        self.diffFull = diffFull
        self.typing = typing
        self.inTable = inTable
    }
}

public enum LogKey {
    static let f7: UInt16 = 98
    static let escape: UInt16 = 53
    static let up: UInt16 = 126
    static let down: UInt16 = 125

    public static func action(keyCode: UInt16, chars: String, flags: NSEvent.ModifierFlags, _ ctx: LogKeyContext) -> LogKeyAction? {
        guard !ctx.typing else { return nil }
        let f = flags.intersection([.command, .control, .option, .shift])
        let plain = !f.contains(.command) && !f.contains(.control) && !f.contains(.option)
        let key = chars.lowercased()
        if ctx.inTable, plain, f.subtracting(.shift).isEmpty, key == "j" || key == "k" { return .moveRow(key == "j" ? 1 : -1) }
        guard ctx.diffOpen else { return nil }
        if keyCode == escape, f.isEmpty { return ctx.diffFull ? .closeFull : nil }
        if f == [.option], keyCode == up || keyCode == down { return .stepCommit(keyCode == up ? -1 : 1) }
        if keyCode == f7, f.subtracting(.shift).isEmpty { return .stepBlock(f.contains(.shift) ? -1 : 1) }
        guard plain else { return nil }
        if !ctx.inTable, key == "j" || key == "k" { return .stepBlock(key == "j" ? 1 : -1) }
        if key == "]" { return .stepFile(1) }
        if key == "[" { return .stepFile(-1) }
        return nil
    }

    @MainActor
    public static func context(window: NSWindow?, scope: NSView, diffOpen: Bool, diffFull: Bool) -> LogKeyContext? {
        guard let window, window.isKeyWindow, let fr = window.firstResponder else { return nil }
        if fr is NSText { return LogKeyContext(diffOpen: diffOpen, diffFull: diffFull, typing: true, inTable: false) }
        guard let view = fr as? NSView, view.window === window, !view.isHiddenOrHasHiddenAncestor, !(view is any KeyReserving) else { return nil }
        let inside = scope.convert(scope.bounds, to: nil)
        let at = view.convert(CGPoint(x: view.bounds.midX, y: view.bounds.midY), to: nil)
        guard inside.contains(at) else { return nil }
        let table = (view as? NSTableView)?.accessibilityIdentifier() == KitID.make("table", "git.log")
        return LogKeyContext(diffOpen: diffOpen, diffFull: diffFull, typing: false, inTable: table)
    }
}

struct LogKeyMonitor: NSViewRepresentable {
    let handle: @MainActor (NSEvent, NSView) -> Bool

    func makeNSView(context: Context) -> LogKeyScopeView {
        let v = LogKeyScopeView()
        v.handle = handle
        return v
    }

    func updateNSView(_ v: LogKeyScopeView, context: Context) {
        v.handle = handle
    }

    static func dismantleNSView(_ v: LogKeyScopeView, coordinator: ()) {
        v.remove()
    }
}

final class LogKeyScopeView: NSView {
    var handle: @MainActor (NSEvent, NSView) -> Bool = { _, _ in false }
    private var token: Any?

    override var acceptsFirstResponder: Bool { false }

    override func hitTest(_ point: NSPoint) -> NSView? { nil }

    override func viewDidMoveToWindow() {
        super.viewDidMoveToWindow()
        remove()
        guard window != nil else { return }
        token = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { [weak self] event in
            guard let self, event.window === self.window else { return event }
            let used = MainActor.assumeIsolated { self.handle(event, self) }
            return used ? nil : event
        }
    }

    func remove() {
        if let token { NSEvent.removeMonitor(token) }
        token = nil
    }

}

extension GitLogModel {
    @MainActor
    func perform(_ action: LogKeyAction) {
        switch action {
        case .stepBlock(let d): if blockCount > 0 { stepBlock(d) } else { stepFile(d) }
        case .stepFile(let d): stepFile(d)
        case .stepCommit(let d), .moveRow(let d): stepCommit(d)
        case .closeFull: closeFull()
        }
    }

    @MainActor
    func handleKey(_ event: NSEvent, in scope: NSView) -> Bool {
        guard let ctx = LogKey.context(window: scope.window, scope: scope, diffOpen: diffOpen, diffFull: diffFull),
              let action = LogKey.action(keyCode: event.keyCode, chars: event.charactersIgnoringModifiers ?? "", flags: event.modifierFlags, ctx) else { return false }
        perform(action)
        return true
    }
}
