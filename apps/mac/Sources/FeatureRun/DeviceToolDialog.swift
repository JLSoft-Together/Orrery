import SwiftUI
import OrreryBridge
import OrreryUI

public struct DeviceToolDialog: View {
    let session: DeviceToolSession
    let dismiss: () -> Void

    public init(session: DeviceToolSession, dismiss: @escaping () -> Void) {
        self.session = session
        self.dismiss = dismiss
    }

    public var body: some View {
        content
            .onDisappear { Task { await session.end() } }
    }

    @ViewBuilder private var content: some View {
        switch session.kind {
        case .capture(let m): DeviceCaptureView(model: m, name: session.deviceName, dismiss: dismiss)
        case .uiTest(let m): DeviceUiTestView(model: m, name: session.deviceName, dismiss: dismiss)
        case .appData(let m): DeviceAppDataView(model: m, name: session.deviceName, dismiss: dismiss)
        case .perf(let m): DevicePerfView(model: m, name: session.deviceName, dismiss: dismiss)
        case .files(let m): DeviceFilesView(model: m, name: session.deviceName, dismiss: dismiss)
        }
    }
}

enum DeviceToolLayout {
    static let bodyHeight: CGFloat = 380
    static let imageHeight: CGFloat = 420
    static let keyColumn: CGFloat = 200
    static let folderField: CGFloat = 220
    static let sizeColumn: CGFloat = 80
    static let timeColumn: CGFloat = 150
    static let labelColumn: CGFloat = 96
    static let densityField: CGFloat = 160
    static let setEditor: CGFloat = 90
}

struct ToolTitle {
    static func text(_ buttonKey: String, _ device: String) -> String {
        L.f("devtools.title", L.s(buttonKey), device)
    }
}

struct ToolFailure: View {
    let message: String
    let id: String
    let retry: () -> Void

    var body: some View {
        Banner(.error, title: L.s("devtools.failed"), tone: .status(.error), content: {
            KitText(message, .small, tone: .secondary, lines: 4)
        }, actions: {
            KitButton(L.s("devices.retry"), icon: .refresh, id: "\(id)-retry", action: retry)
        })
        .kitID("status", "\(id)-error")
    }
}

struct ToolLoading: View {
    let rows: Int
    let id: String

    var body: some View {
        ShimmerRows(count: rows)
            .frame(maxWidth: .infinity, minHeight: Size.row * CGFloat(rows), alignment: .topLeading)
            .accessibilityElement(children: .ignore)
            .accessibilityLabel(L.s("devtools.loading"))
            .kitID("status", "\(id)-loading")
    }
}

struct PkgField: View {
    @Binding var text: String
    let valid: Bool
    let id: String
    let submit: () -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            FieldGroup(L.s("devtools.pkg.label")) {
                KitTextField(L.s("devtools.pkg.placeholder"), text: $text, icon: .project, id: id, onSubmit: submit)
            }
            if !valid { KitText(L.s("devtools.pkg.invalid"), .caption, tone: .status(.error), lines: 2) }
        }
    }
}

struct ToolFooter: View {
    let dismiss: () -> Void
    let id: String

    var body: some View {
        Spacer(minLength: 0)
        KitButton(L.s("action.close"), size: .md, key: .cancel, id: "\(id)-close", action: dismiss)
    }
}

struct ToolHeaderRow<Trailing: View>: View {
    let text: String
    let trailing: Trailing

    init(_ text: String, @ViewBuilder trailing: () -> Trailing) {
        self.text = text
        self.trailing = trailing()
    }

    var body: some View {
        HStack(spacing: Space.md) {
            KitText(text, .bodyStrong).frame(maxWidth: .infinity, alignment: .leading)
            trailing
        }
    }
}
