import SwiftUI
import OrreryBridge
import OrreryUI

enum DiffOptionChoices {
    static let contexts = [3, 5, 10]

    static func applying(_ edit: (inout DiffOptions) -> Void, to base: DiffOptions) -> DiffOptions {
        var next = base
        edit(&next)
        if !contexts.contains(next.context) { next.context = base.context }
        return next
    }
}

extension ChangesModel {
    public func changeOptions(_ edit: (inout DiffOptions) -> Void) {
        let next = DiffOptionChoices.applying(edit, to: diffOptions)
        Task { await setOptions(next) }
    }
}

struct DiffOptionsButton: View {
    @Bindable var model: ChangesModel
    @State private var open = false

    var body: some View {
        IconButton(.sliders, label: L.s("diff.options"), size: .sm, id: "diff.options") { open.toggle() }
            .popover(isPresented: $open, arrowEdge: .bottom) {
                PopoverCard(width: 340, id: "diff.options") { content }
            }
    }

    private var content: some View {
        VStack(alignment: .leading, spacing: Space.lg) {
            FieldGroup(L.s("diff.opt.highlight")) {
                Segmented(DiffHighlightMode.allCases.map { ($0, L.s("diff.hl.\($0.rawValue)")) }, selection: Binding(
                    get: { model.diffOptions.highlight }, set: { v in model.changeOptions { $0.highlight = v } }
                ), id: "diff.opt.highlight")
            }
            FieldGroup(L.s("diff.opt.context")) {
                Segmented(DiffOptionChoices.contexts.map { ($0, String($0)) }, selection: Binding(
                    get: { model.diffOptions.context }, set: { v in model.changeOptions { $0.context = v } }
                ), id: "diff.opt.context")
            }
            row(L.s("diff.opt.collapse"), id: "diff.opt.collapse", isOn: Binding(
                get: { model.diffOptions.collapse }, set: { v in model.changeOptions { $0.collapse = v } }
            ))
            row(L.s("diff.opt.align"), id: "diff.opt.align", isOn: Binding(
                get: { model.diffOptions.align }, set: { v in model.changeOptions { $0.align = v } }
            ))
            .disabled(model.layout != .split)
        }
        .padding(Space.lg)
    }

    private func row(_ title: String, id: String, isOn: Binding<Bool>) -> some View {
        HStack(spacing: Space.md) {
            KitText(title, .small).frame(maxWidth: .infinity, alignment: .leading)
            KitToggle(title, id: id, isOn: isOn)
        }
    }
}
