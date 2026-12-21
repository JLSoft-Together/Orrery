import SwiftUI
import AppKit
import OrreryUI

public struct UsageColumnWidths: Equatable, Sendable {
    public static let storageKey = "ccm.mac.usage.cols.v1"
    public static let step: CGFloat = 8
    public static let minWidth: CGFloat = 48
    public static let maxFactor: CGFloat = 1.6
    public static let nameMin: CGFloat = 140
    public static let defaults: [UsageSortKey: CGFloat] = [
        .tokens: Size.statColumn, .cost: Size.statColumn, .models: Size.statColumn * 0.75, .days: Size.statColumn * 0.75, .last: Size.statColumn * 1.1,
    ]

    public private(set) var widths: [UsageSortKey: CGFloat]

    public init(_ widths: [UsageSortKey: CGFloat] = defaults) {
        self.widths = widths
        normalize()
    }

    public static func fixed(_ key: UsageSortKey) -> Bool { key != .name }

    public func width(_ key: UsageSortKey) -> CGFloat? {
        Self.fixed(key) ? (widths[key] ?? Self.defaults[key]) : nil
    }

    public var isDefault: Bool { widths == Self.defaults }

    public mutating func resize(_ key: UsageSortKey, to value: CGFloat) {
        guard Self.fixed(key), let base = Self.defaults[key] else { return }
        widths[key] = min(max(value, Self.minWidth), base * Self.maxFactor)
    }

    public mutating func nudge(_ key: UsageSortKey, by delta: CGFloat) {
        guard let w = width(key) else { return }
        resize(key, to: w + delta)
    }

    public mutating func reset() { widths = Self.defaults }

    public var totalFixed: CGFloat { widths.values.reduce(0, +) }

    public static func budget(available: CGFloat, gap: CGFloat) -> CGFloat {
        max(0, available - nameMin - gap * CGFloat(defaults.count))
    }

    public func fitted(available: CGFloat, gap: CGFloat) -> UsageColumnWidths {
        let room = Self.budget(available: available, gap: gap)
        guard totalFixed > room, totalFixed > 0 else { return self }
        var out = self
        let scale = room / totalFixed
        for (k, v) in widths { out.widths[k] = max(Self.minWidth, (v * scale).rounded(.down)) }
        return out
    }

    public mutating func resize(_ key: UsageSortKey, to value: CGFloat, available: CGFloat, gap: CGFloat) {
        guard Self.fixed(key) else { return }
        let others = widths.reduce(CGFloat(0)) { $0 + ($1.key == key ? 0 : $1.value) }
        let cap = max(Self.minWidth, Self.budget(available: available, gap: gap) - others)
        resize(key, to: min(value, cap))
    }

    private mutating func normalize() {
        for (k, v) in widths { resize(k, to: v) }
        for (k, v) in Self.defaults where widths[k] == nil { widths[k] = v }
    }

    public func encoded() -> Data? {
        try? JSONEncoder().encode(Dictionary(uniqueKeysWithValues: widths.map { ($0.key.rawValue, Double($0.value)) }))
    }

    public static func decode(_ data: Data?) -> UsageColumnWidths {
        guard let data, let raw = try? JSONDecoder().decode([String: Double].self, from: data) else { return UsageColumnWidths() }
        var out: [UsageSortKey: CGFloat] = [:]
        for (k, v) in raw { if let key = UsageSortKey(rawValue: k) { out[key] = CGFloat(v) } }
        return UsageColumnWidths(out)
    }
}

struct UsageColumnGrip: View {
    let key: UsageSortKey
    @Binding var widths: UsageColumnWidths
    let available: CGFloat
    let gap: CGFloat
    @State private var start: CGFloat?
    @State private var hovering = false

    var body: some View {
        DividerChrome(vertical: true, hovering: hovering, dragging: start != nil)
            .frame(width: DividerLook.hit)
            .contentShape(Rectangle())
            .onHover { inside in
                guard inside != hovering else { return }
                hovering = inside
                if inside { NSCursor.resizeLeftRight.push() } else { NSCursor.pop() }
            }
            .onDisappear {
                if hovering {
                    hovering = false
                    NSCursor.pop()
                }
            }
            .gesture(
                DragGesture(minimumDistance: 1, coordinateSpace: .global)
                    .onChanged { g in
                        if start == nil { start = widths.width(key) }
                        if let start { widths.resize(key, to: start - g.translation.width, available: available, gap: gap) }
                    }
                    .onEnded { _ in start = nil }
            )
            .accessibilityElement()
            .accessibilityLabel(L.f("usage.col.resize", L.s("usage.col.\(key.rawValue)")))
            .accessibilityValue(String(Int(widths.width(key) ?? 0)))
            .accessibilityAdjustableAction { dir in
                let w = widths.width(key) ?? 0
                widths.resize(key, to: w + (dir == .increment ? UsageColumnWidths.step : -UsageColumnWidths.step), available: available, gap: gap)
            }
            .kitID("splitter", "usage-col-\(key.rawValue)")
    }

}
