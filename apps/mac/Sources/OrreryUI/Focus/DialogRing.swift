import AppKit
import SwiftUI

@MainActor
protocol DialogStopping: NSView {
    var stopEnabled: Bool { get }
    var holdsFocus: Bool { get }
    var press: (() -> Void)? { get }
    var opensMenu: Bool { get }
    func takeFocus()
}

extension DialogStopping {
    var opensMenu: Bool { false }
}

public enum DialogOrder {
    public static let rowTolerance: CGFloat = 8

    public static func order(_ frames: [CGRect]) -> [Int] {
        var rows: [[Int]] = []
        for i in frames.indices.sorted(by: { frames[$0].midY > frames[$1].midY }) {
            if let first = rows.last?.first, abs(frames[first].midY - frames[i].midY) <= rowTolerance {
                rows[rows.count - 1].append(i)
            } else {
                rows.append([i])
            }
        }
        return rows.flatMap { $0.sorted { frames[$0].minX < frames[$1].minX } }
    }
}

@MainActor
public final class DialogRing {
    private let views = NSHashTable<NSView>.weakObjects()
    private static var open: [Weak] = []

    private struct Weak { weak var ring: DialogRing? }

    public init() {}

    func add(_ view: any DialogStopping) {
        views.add(view)
    }

    func remove(_ view: NSView) {
        views.remove(view)
    }

    func activate() {
        Self.open.removeAll { $0.ring == nil || $0.ring === self }
        Self.open.append(Weak(ring: self))
    }

    func deactivate() {
        Self.open.removeAll { $0.ring == nil || $0.ring === self }
    }

    func isTop(in window: NSWindow) -> Bool {
        Self.open.last { $0.ring?.window === window }?.ring === self
    }

    weak var window: NSWindow?

    func stops() -> [any DialogStopping] {
        let live = views.allObjects.compactMap { $0 as? any DialogStopping }.filter {
            $0.window != nil && $0.window === window && $0.stopEnabled && !$0.isHiddenOrHasHiddenAncestor && $0.bounds.width > 0 && $0.bounds.height > 0
        }
        return DialogOrder.order(live.map { $0.convert($0.bounds, to: nil) }).map { live[$0] }
    }

    public func move(_ step: Int) {
        let list = stops()
        let at = list.firstIndex { $0.holdsFocus } ?? -1
        let next = FocusWrap.index(at: at, step: step, count: list.count)
        if next >= 0 { list[next].takeFocus() }
    }

    func press() -> Bool {
        guard let stop = stops().first(where: { $0.holdsFocus }), let press = stop.press else { return false }
        press()
        return true
    }

    func openMenu() -> Bool {
        guard stops().contains(where: { $0.holdsFocus && $0.opensMenu }) else { return false }
        return press()
    }
}

private struct DialogRingKey: EnvironmentKey {
    static let defaultValue: DialogRing? = nil
}

extension EnvironmentValues {
    var dialogRing: DialogRing? {
        get { self[DialogRingKey.self] }
        set { self[DialogRingKey.self] = newValue }
    }
}

final class DialogStopView: NSView, DialogStopping {
    var stopEnabled = true
    var holdsFocus = false
    var press: (() -> Void)?
    var opensMenu = false
    var focus: () -> Void = {}
    weak var ring: DialogRing?

    func takeFocus() {
        focus()
    }

    override func hitTest(_ point: NSPoint) -> NSView? {
        nil
    }
}

private struct DialogStopAnchor: NSViewRepresentable {
    let ring: DialogRing
    let enabled: Bool
    let focused: Bool
    let press: (() -> Void)?
    let opensMenu: Bool
    let focus: () -> Void

    func makeNSView(context: Context) -> DialogStopView {
        DialogStopView()
    }

    func updateNSView(_ v: DialogStopView, context: Context) {
        v.ring = ring
        v.stopEnabled = enabled
        v.holdsFocus = focused
        v.press = press
        v.opensMenu = opensMenu
        v.focus = focus
        ring.add(v)
    }

    static func dismantleNSView(_ v: DialogStopView, coordinator: ()) {
        v.ring?.remove(v)
    }
}

private struct DialogRegister: ViewModifier {
    @Environment(\.dialogRing) private var ring
    @Environment(\.isEnabled) private var enabled
    let focused: FocusState<Bool>.Binding
    let on: Bool
    let press: (() -> Void)?
    var opensMenu = false

    func body(content: Content) -> some View {
        if let ring {
            content.background {
                DialogStopAnchor(ring: ring, enabled: on && enabled, focused: focused.wrappedValue, press: press, opensMenu: opensMenu) { focused.wrappedValue = true }
            }
        } else {
            content
        }
    }
}

private struct DialogStop<S: Shape>: ViewModifier {
    @Environment(\.dialogRing) private var ring
    @Environment(ThemeStore.self) private var theme
    @FocusState private var focused: Bool
    let on: Bool
    let outline: S?
    let press: (() -> Void)?
    var opensMenu = false

    func body(content: Content) -> some View {
        if ring != nil {
            content
                .focusable(on)
                .focused($focused)
                .focusEffectDisabled()
                .modifier(DialogRegister(focused: $focused, on: on, press: press, opensMenu: opensMenu))
                .overlay {
                    if focused, let outline {
                        outline.stroke(theme.palette.accent.color, lineWidth: Size.focusRing).allowsHitTesting(false)
                    }
                }
        } else {
            content
        }
    }
}

struct DialogFocusable<S: Shape>: ViewModifier {
    @Environment(\.dialogRing) private var ring
    let on: Bool
    let outline: S?
    let press: (() -> Void)?

    func body(content: Content) -> some View {
        if ring != nil {
            content.modifier(DialogStop(on: on, outline: outline, press: press))
        } else {
            content.focusable(on, interactions: .activate)
        }
    }
}

public extension View {
    func dialogRegister(_ focused: FocusState<Bool>.Binding, on: Bool = true) -> some View {
        modifier(DialogRegister(focused: focused, on: on, press: nil))
    }

    internal func dialogStop<S: Shape>(_ on: Bool = true, outline: S, opensMenu: Bool = false, press: @escaping () -> Void) -> some View {
        modifier(DialogStop(on: on, outline: outline, press: press, opensMenu: opensMenu))
    }
}
