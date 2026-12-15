import SwiftUI
import OrreryBridge

public struct AgeText: View {
    @Environment(AgeClock.self) private var clock: AgeClock?
    let iso: String?
    let date: Date?
    let prefix: String?
    let style: TypeStyle
    let tone: Tone

    public init(_ iso: String?, prefix: String? = nil, style: TypeStyle = .small, tone: Tone = .tertiary) {
        self.iso = iso
        self.date = nil
        self.prefix = prefix
        self.style = style
        self.tone = tone
    }

    public init(date: Date?, prefix: String? = nil, style: TypeStyle = .small, tone: Tone = .tertiary) {
        self.iso = nil
        self.date = date
        self.prefix = prefix
        self.style = style
        self.tone = tone
    }

    public var body: some View {
        let now = clock?.now ?? Date()
        let age = date.map { Format.age($0, now: now) } ?? Format.age(iso, now: now)
        if !age.isEmpty {
            KitText(prefix.map { "\($0) \(age)" } ?? age, style, tone: tone).monospacedDigit().fixedSize()
        }
    }
}

public struct ClockReader<Content: View>: View {
    @Environment(AgeClock.self) private var clock: AgeClock?
    let content: (Date) -> Content

    public init(@ViewBuilder content: @escaping (Date) -> Content) {
        self.content = content
    }

    public var body: some View {
        content(clock?.now ?? Date())
    }
}
