import SwiftUI
import OrreryBridge
import OrreryUI

struct ToolScroll<Content: View>: View {
    @ViewBuilder let content: Content

    var body: some View {
        ScrollView(.vertical) {
            VStack(alignment: .leading, spacing: Space.md) { content }
                .padding(.horizontal, Space.x3)
                .padding(.vertical, Space.lg)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

struct ToolHeading: View {
    let text: String

    init(_ text: String) { self.text = text }

    var body: some View {
        KitText(text, .bodyStrong)
            .frame(maxWidth: .infinity, alignment: .leading)
            .padding(.top, Space.sm)
            .accessibilityAddTraits(.isHeader)
    }
}

struct ToolHint: View {
    let text: String

    init(_ text: String) { self.text = text }

    var body: some View {
        KitText(text, .small, tone: .tertiary, lines: nil)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct ToolMono: View {
    let text: String
    var lines: Int? = nil

    var body: some View {
        KitText(text, .mono, tone: .secondary, lines: lines)
            .textSelection(.enabled)
            .fixedSize(horizontal: false, vertical: true)
            .frame(maxWidth: .infinity, alignment: .leading)
    }
}

struct ToolRow<Tags: View, Trailing: View>: View {
    let title: String
    var detail: String = ""
    var mono = false
    @ViewBuilder var tags: Tags
    @ViewBuilder var trailing: Trailing

    var body: some View {
        HStack(alignment: .top, spacing: Space.md) {
            VStack(alignment: .leading, spacing: Space.xs) {
                KitText(title, mono ? .mono : .bodyStrong, lines: 2, truncation: .middle)
                if !detail.isEmpty { KitText(detail, .small, tone: .tertiary, lines: 3, truncation: .middle) }
                HStack(spacing: Space.xs) { tags }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            HStack(spacing: Space.sm) { trailing }
        }
        .padding(.vertical, Space.sm)
        .hairline(.bottom)
        .accessibilityElement(children: .contain)
    }
}

struct ToolFailure: View {
    let fail: ToolFail
    var retry: (() -> Void)? = nil

    var body: some View {
        HStack(alignment: .top, spacing: Space.md) {
            InlineNote(fail.message, tone: .status(.error), icon: .toolFailed)
            if let retry { KitButton(L.s("m9.retry"), icon: .refresh, action: retry) }
        }
    }
}

struct ToolLoad<T: Sendable & Equatable, Content: View>: View {
    let state: ToolState<T>
    var rows = 4
    let retry: () -> Void
    @ViewBuilder let content: (T) -> Content

    var body: some View {
        switch state {
        case .loading: ShimmerRows(count: rows)
        case .failed(let f): ToolFailure(fail: f, retry: retry)
        case .ready(let v): content(v)
        }
    }
}

enum ToolText {
    static func size(_ bytes: Int) -> String { String(format: "%.1f KB", Double(bytes) / 1024) }
}
