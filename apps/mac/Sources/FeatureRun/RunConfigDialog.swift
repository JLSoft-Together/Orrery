import SwiftUI
import OrreryBridge
import OrreryUI

struct RunConfigDialog: View {
    @Bindable var model: RunConfigEditor

    var body: some View {
        ZStack {
            DialogCard(.settings, title: L.s("m5.cfg.title"), dismiss: { model.close() }, id: "run-config") {
                content
            } footer: {
                KitButton(L.s("m5.cfg.reload"), icon: .refresh, disabled: model.busy) { model.reload() }
                KitButton(L.s("m5.cfg.delete"), icon: .trash, variant: .danger, disabled: model.draft?.id == nil || model.busy) { model.requestDelete() }
                Spacer(minLength: 0)
                KitButton(L.s("action.close"), size: .md) { model.close() }
                KitButton(L.s("m5.cfg.save"), icon: .check, variant: .primary, size: .md, disabled: !model.canSave) { Task { await model.save() } }
            }
            if let p = model.pending { confirm(p) }
        }
    }

    private func confirm(_ p: RunConfigEditor.Pending) -> some View {
        let delete = p == .delete
        return ConfirmCard(
            delete ? .trash : .discard,
            title: delete ? L.f("m5.cfg.deleteTitle", model.draft?.name ?? "") : L.s("m5.cfg.discardTitle"),
            message: L.s(delete ? "m5.cfg.deleteBody" : "m5.cfg.discardBody"),
            confirmTitle: L.s(delete ? "m5.cfg.delete" : "m5.cfg.discard"),
            confirm: { Task { await model.confirmPending() } }, cancel: { model.pending = nil }
        )
    }

    @ViewBuilder private var content: some View {
        switch model.configs {
        case .idle, .loading:
            ShimmerRows(count: 6).frame(height: Size.runLog)
        case .failed(let e):
            Banner(.error, title: L.s(e.key), tone: .status(.error), content: {
                KitText(e.detail, .small, tone: .secondary, lines: 3)
            }, actions: {
                KitButton(L.s("m5.retry"), icon: .refresh) { Task { await model.load() } }
            })
            .frame(height: Size.runLog, alignment: .top)
        case .ready(let all):
            HStack(alignment: .top, spacing: Space.xl) {
                list(all)
                ScrollView(.vertical) {
                    if let d = model.draft {
                        form(d)
                    } else {
                        KitText(L.s("m5.cfg.empty"), .small, tone: .tertiary, lines: 3)
                    }
                }
                .frame(maxWidth: .infinity)
            }
            .frame(height: Size.runLog)
            notes
        }
    }

    private func list(_ all: [RunConfigDraft]) -> some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: Space.xxs) {
                    ForEach(all, id: \.id) { c in
                        Button { model.select(c.id ?? "") } label: {
                            HStack(spacing: Space.sm) {
                                KitIcon(c.id == model.draft?.id ? .check : .file, size: .sm, tone: c.id == model.draft?.id ? .accent : .tertiary)
                                KitText(c.name, .body)
                                Spacer(minLength: 0)
                            }
                            .frame(height: Size.row)
                            .contentShape(Rectangle())
                        }
                        .buttonStyle(.plain)
                        .focusEffectDisabled()
                        .kitFocusable(outline: KitShape.control) { model.select(c.id ?? "") }
                        .accessibilityAddTraits(c.id == model.draft?.id ? .isSelected : [])
                    }
                }
            }
            ForEach(ConfigKind.allCases, id: \.self) { k in
                KitButton(L.s("m5.cfg.add.\(k.rawValue)"), icon: .plus) { model.create(k) }
            }
        }
        .frame(width: Size.runPicker, alignment: .leading)
    }

    private func form(_ d: RunConfigDraft) -> some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.f("m5.cfg.meta", L.s("m5.cfg.kind.\(d.kind.rawValue)"), L.s(d.shared ? "m5.cfg.shared" : "m5.cfg.personal")), .caption, tone: .tertiary)
            ForEach(d.kind.fields, id: \.self) { f in
                FieldGroup(L.s("m5.cfg.f.\(f)")) {
                    KitTextField(L.s("m5.cfg.f.\(f)"), text: Binding(get: { model.draft?[f] ?? "" }, set: { model.set(f, $0) }), id: "run-config-\(f)")
                }
            }
            FieldGroup(L.s("m5.cfg.env")) {
                ForEach(d.envKeys, id: \.self) { key in
                    let shown = model.revealed.contains(key)
                    HStack(spacing: Space.md) {
                        KitText(key, .bodyStrong, truncation: .middle)
                        KitText(d.envShown(key, revealed: shown), .small, tone: .secondary, truncation: .middle)
                            .frame(maxWidth: .infinity, alignment: .leading)
                        KitButton(L.s(shown ? "m5.cfg.hide" : "m5.cfg.reveal")) { model.toggleReveal(key) }
                        IconButton(.edit, label: L.f("m5.cfg.editEnv", key)) { model.editEnv(key) }
                        IconButton(.trash, label: L.f("m5.cfg.removeEnv", key)) { model.removeEnv(key) }
                    }
                }
                HStack(spacing: Space.md) {
                    KitTextField(L.s("m5.cfg.envKey"), text: $model.envKey, id: "run-config-env-key")
                    KitSecretField(L.s(model.editingKey == nil ? "m5.cfg.envValue" : "m5.cfg.envKeep"), text: $model.envValue, id: "run-config-env-value") { model.applyEnv() }
                    KitButton(L.s(model.editingKey == nil ? "m5.cfg.addEnv" : "m5.cfg.setEnv"), disabled: !model.canAddEnv) { model.applyEnv() }
                }
                if d.shared { KitText(L.s("m5.cfg.sharedEnv"), .caption, tone: .tertiary, lines: 2) }
            }
        }
    }

    @ViewBuilder private var notes: some View {
        if model.conflict {
            Banner(.waiting, title: L.s("m5.cfg.conflictTitle"), tone: .status(.waiting), content: {
                KitText(L.s("m5.cfg.conflictBody"), .small, tone: .secondary, lines: 3)
            }, actions: {
                KitButton(L.s("m5.cfg.reload"), icon: .refresh) { model.reload() }
            })
        } else if let e = model.error {
            InlineNote(e, tone: .status(.error), icon: .error)
        } else if let n = model.note {
            InlineNote(n, tone: .status(.done), icon: .done)
        } else if model.dirty {
            InlineNote(L.s("m5.cfg.dirty"), icon: .info)
        }
    }
}

struct RunImportDialog: View {
    let model: RunImportModel
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.importFile, title: L.s("m5.imp.title"), dismiss: dismiss, size: .lg, id: "run-import") {
            switch model.items {
            case .idle, .loading:
                ShimmerRows(count: 5).frame(height: Size.runLog)
            case .failed(let e):
                RunDialogScroll { InlineNote("\(L.s(e.key)) \(e.detail)", tone: .status(.error), icon: .error) }
            case .ready(let items):
                RunDialogScroll {
                    if items.isEmpty { KitText(L.s("m5.imp.empty"), .small, tone: .tertiary, lines: 3) }
                    ForEach(items) { c in
                        RunInfoRow(RunInfo(
                            id: c.id, title: c.draft.name, detail: c.draft.summary, meta: L.s("m5.cfg.kind.\(c.draft.kind.rawValue)"),
                            look: c.imported ? .ok : c.clash ? .warn : .unknown, status: L.s(c.imported ? "m5.imp.imported" : c.clash ? "m5.imp.clash" : "m5.imp.new")
                        )) {
                            if !c.imported {
                                KitToggle(L.s("m5.imp.pick"), isOn: Binding(get: { model.picked.contains(c.id) }, set: { _ in model.toggle(c.id) }))
                            }
                        }
                    }
                }
            }
            if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
            if let n = model.note { InlineNote(n, icon: .done) }
        } footer: {
            KitButton(L.s("m5.imp.rescan"), icon: .refresh, disabled: model.items.isLoading) { Task { await model.scan() } }
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
            KitButton(L.f("m5.imp.import", model.picked.count), icon: .importFile, variant: .primary, size: .md, disabled: !model.canImport) { Task { await model.importPicked() } }
        }
    }
}
