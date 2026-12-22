import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

public struct TextCompareDialog: View {
    @Bindable var model: TextCompareModel
    let dismiss: () -> Void

    public init(model: TextCompareModel, dismiss: @escaping () -> Void) {
        self.model = model
        self.dismiss = dismiss
    }

    public var body: some View {
        DialogCard(.diff, title: L.s("m8.text.title"), dismiss: dismiss, size: .xl, id: "text-compare") {
            HStack(alignment: .top, spacing: Space.md) {
                side("m8.text.left", text: $model.left)
                side("m8.text.right", text: $model.right)
            }
            result
                .frame(height: Size.row * 9)
                .frame(maxWidth: .infinity)
        } footer: {
            Spacer(minLength: Space.md)
            KitButton(L.s("action.close"), variant: .ghost, key: .cancel, action: dismiss)
            KitButton(L.s("m8.text.run"), icon: .diff, variant: .primary, disabled: model.state == .working, id: "text-compare-run") { Task { await model.run() } }
        }
    }

    private func side(_ title: String, text: Binding<String>) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.sm) {
                KitText(L.s(title), .bodyStrong)
                Spacer(minLength: 0)
                KitButton(L.s("m8.text.paste"), variant: .ghost, id: title + ".paste") {
                    if let s = NSPasteboard.general.string(forType: .string) { text.wrappedValue = s }
                }
                KitButton(L.s("m8.text.clear"), variant: .ghost, id: title + ".clear") { text.wrappedValue = "" }
            }
            TextEditor(text: text)
                .font(Font(Fonts.code(size: 12, scaled: false)))
                .scrollContentBackground(.hidden)
                .frame(height: Size.row * 5)
                .kitSurface(.sunken)
                .accessibilityLabel(L.s(title))
        }
        .frame(maxWidth: .infinity)
    }

    @ViewBuilder private var result: some View {
        switch model.state {
        case .idle:
            KitText(L.s("m8.text.idle"), .small, tone: .tertiary, lines: 3).frame(maxHeight: .infinity, alignment: .top)
        case .working:
            ShimmerRows(count: 6).frame(maxHeight: .infinity, alignment: .top)
        case .identical:
            InlineNote(L.s("m8.text.identical"), tone: .status(.done), icon: .done).frame(maxHeight: .infinity, alignment: .top)
        case .tooLarge(let side):
            InlineNote(
                L.f("m8.text.tooLarge", L.s(side == .left ? "m8.text.left" : "m8.text.right"), TextCompareModel.maxBytes / 1024, TextCompareModel.maxLines),
                tone: .status(.error), icon: .error
            )
            .frame(maxHeight: .infinity, alignment: .top)
        case .differs(let diff):
            CodeView(DraftCompareView.lines(diff), style: CodeLineStyle(wrap: true, twoGutters: true), minimap: false)
                .kitSurface(.sunken)
        }
    }
}
