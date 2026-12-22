import SwiftUI
import AppKit
import Observation
import OrreryUI

@MainActor
@Observable
public final class DevToolsModel {
    var tool = DevTool.jwt {
        didSet {
            guard tool != oldValue else { return }
            decode = false
            copied = nil
        }
    }
    var decode = false {
        didSet { if decode != oldValue { copied = nil } }
    }
    var input = "" {
        didSet { if input != oldValue { copied = nil } }
    }
    var seed: DevRng
    var copied: Int?
    @ObservationIgnored let now: () -> Date
    @ObservationIgnored let zone: TimeZone
    @ObservationIgnored var copy: (String) -> Void = {
        NSPasteboard.general.clearContents()
        NSPasteboard.general.setString($0, forType: .string)
    }

    public init() {
        seed = .random()
        now = { Date() }
        zone = .current
    }

    init(seed: DevRng, now: @escaping () -> Date, zone: TimeZone) {
        self.seed = seed
        self.now = now
        self.zone = zone
    }

    var output: DevOutput {
        var rng = seed
        return DevToolsCore.outputs(tool, input, decode: decode, now: Int(now().timeIntervalSince1970), zone: zone, rng: &rng)
    }

    func copyRow(_ index: Int, _ value: String) {
        copy(value)
        copied = index
    }
}

public struct DevToolsDialog: View {
    public static let size = CGSize(width: 640, height: 560)
    @Bindable var model: DevToolsModel
    let dismiss: () -> Void

    public init(model: DevToolsModel, dismiss: @escaping () -> Void) {
        self.model = model
        self.dismiss = dismiss
    }

    public var body: some View {
        SizedDialog(.settings, title: L.s("cmd.devTools"), size: Self.size, dismiss: dismiss) {
            ToolScroll {
                Segmented(DevTool.allCases.map { ($0, L.s("devtools.tool.\($0.rawValue)")) }, selection: $model.tool, label: L.s("cmd.devTools"), id: "devtools")
                modes
                KitTextArea(L.s("devtools.input"), text: $model.input, id: "devtools", minLines: 2, maxLines: 6) {}
                output
            }
        } footer: {
            ToolHint(L.s("devtools.local"))
            if model.tool == .uuid {
                KitButton(L.s("devtools.uuid.again"), icon: .refresh) { model.seed = .random() }
            }
            KitButton(L.s("action.close"), key: .cancel, action: dismiss)
        }
    }

    @ViewBuilder private var modes: some View {
        switch model.tool {
        case .base64, .url:
            Segmented([(false, L.s("devtools.encode")), (true, L.s("devtools.decode"))], selection: $model.decode, label: L.s("devtools.mode"), id: "devtoolsMode")
        case .uuid:
            Segmented([(false, L.s("devtools.uuid.v4")), (true, L.s("devtools.uuid.v7"))], selection: $model.decode, label: L.s("devtools.mode"), id: "devtoolsMode")
        default:
            EmptyView()
        }
    }

    @ViewBuilder private var output: some View {
        switch model.output {
        case .empty: ToolHint(L.s("devtools.hint.\(model.tool.rawValue)"))
        case .error(let key): InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed)
        case .rows(let rows):
            ForEach(Array(rows.enumerated()), id: \.offset) { index, row in
                let shown = row.key.hasSuffix(".state") ? L.s(row.value) : row.value
                VStack(alignment: .leading, spacing: Space.xs) {
                    HStack {
                        KitText(L.s(row.key), .smallStrong, tone: .secondary)
                        Spacer(minLength: 0)
                        IconButton(model.copied == index ? .check : .copy, label: L.f("devtools.copyOf", L.s(row.key)), size: .sm, id: "devtools-copy-\(index)") {
                            model.copyRow(index, shown)
                        }
                    }
                    ToolMono(text: shown)
                }
                .accessibilityElement(children: .contain)
            }
        }
    }
}
