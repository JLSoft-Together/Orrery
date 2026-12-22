import SwiftUI
import OrreryUI

public struct RunInfo: Identifiable, Equatable, Sendable {
    public enum Look: Sendable, Equatable {
        case none, ok, warn, fail, unknown

        var icon: Icon {
            switch self {
            case .none, .unknown: .unknown
            case .ok: .done
            case .warn: .waiting
            case .fail: .error
            }
        }

        var tone: Tone {
            switch self {
            case .none, .unknown: .tertiary
            case .ok: .status(.done)
            case .warn: .status(.waiting)
            case .fail: .status(.error)
            }
        }
    }

    public var id: String
    public var title: String
    public var detail: String
    public var meta: String
    public var look: Look
    public var status: String

    public init(id: String, title: String, detail: String = "", meta: String = "", look: Look = .none, status: String = "") {
        self.id = id
        self.title = title
        self.detail = detail
        self.meta = meta
        self.look = look
        self.status = status
    }
}

struct RunInfoRow<Trailing: View>: View {
    let info: RunInfo
    let trailing: Trailing

    init(_ info: RunInfo, @ViewBuilder trailing: () -> Trailing) {
        self.info = info
        self.trailing = trailing()
    }

    var body: some View {
        HStack(alignment: .top, spacing: Space.md) {
            VStack(alignment: .leading, spacing: Space.xxs) {
                HStack(spacing: Space.md) {
                    KitText(info.title, .bodyStrong, lines: 2)
                    if info.look != .none { Chip(info.status, icon: info.look.icon, tone: info.look.tone) }
                }
                if !info.detail.isEmpty { KitText(info.detail, .small, tone: .secondary, lines: 6) }
                if !info.meta.isEmpty { KitText(info.meta, .caption, tone: .tertiary, truncation: .middle) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            trailing
        }
        .padding(.vertical, Space.xs)
        .accessibilityElement(children: .combine)
    }
}

extension RunInfoRow where Trailing == EmptyView {
    init(_ info: RunInfo) {
        self.init(info) { EmptyView() }
    }
}

struct RunDialogScroll<Content: View>: View {
    let content: Content

    init(@ViewBuilder content: () -> Content) {
        self.content = content()
    }

    var body: some View {
        ScrollView(.vertical) {
            VStack(alignment: .leading, spacing: Space.md) { content }
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .frame(height: Size.runLog)
    }
}
