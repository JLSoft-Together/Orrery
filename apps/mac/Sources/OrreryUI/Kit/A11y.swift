import SwiftUI
import OrreryBridge

public enum A11yText {
    public static func tone(_ tone: Tone) -> String? {
        guard case .status(let s) = tone, s == .working || s == .waiting || s == .error || s == .done else { return nil }
        return L.s(s.labelKey)
    }

    public static func joined(_ parts: String?...) -> String {
        parts.compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: ", ")
    }

    public static func percent(_ fraction: Double) -> String {
        "\(Int((min(max(fraction, 0), 1) * 100).rounded()))%"
    }

    public static let statusOrder: [SessionStatus] = [.error, .waiting, .working, .idle, .done, .stale, .unknown]

    public static func statusSummary(_ statuses: [SessionStatus]) -> String {
        let parts: [String] = statusOrder.compactMap { s in
            let n = statuses.filter { $0 == s }.count
            return n > 0 ? "\(n) \(L.s(s.labelKey))" : nil
        }
        return parts.joined(separator: ", ")
    }

    public static func timeline(_ spec: TimelineSpec) -> String {
        let failed = spec.marks.filter(\.failed).count
        return joined(
            L.s(spec.status.labelKey),
            spec.open ? L.s("kit.timeline.open") : nil,
            failed > 0 ? L.f("kit.timeline.failed", failed) : nil
        )
    }

    public static func fold(_ fold: Bool?) -> String? {
        guard let fold else { return nil }
        return L.s(fold ? "control.expanded" : "control.collapsed")
    }

    public static func regionKey(_ name: String) -> String { "kit.region.\(name)" }

    public static func region(_ name: String) -> String {
        let key = regionKey(name)
        let text = L.s(key)
        return text == key ? name : text
    }

    public static func announces(_ tone: Tone) -> Bool {
        if case .status(let s) = tone { return s == .error || s == .waiting }
        return false
    }

    public static func count(_ n: Int) -> String {
        L.f("kit.count.label", n)
    }
}

extension View {
    func toneA11y(_ tone: Tone?) -> some View {
        modifier(ToneA11yOptional(tone: tone))
    }
}

struct ToneA11yOptional: ViewModifier {
    let tone: Tone?

    func body(content: Content) -> some View {
        if let tone, let label = A11yText.tone(tone) {
            content.accessibilityLabel(label)
        } else {
            content
        }
    }
}
