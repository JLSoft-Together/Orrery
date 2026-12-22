import SwiftUI
import OrreryBridge
import OrreryUI

private let listHeight: CGFloat = 340

struct RecoveryOverlays: View {
    let model: SettingsModel

    var body: some View {
        if model.restore.preview != nil {
            RestoreDialog(model: model)
        }
        if model.bug.preview != nil {
            BugReportDialog(model: model)
        }
        if model.access.asking {
            ConfirmCard(.trash, title: L.s("m11.access.forgetTitle"), message: L.s("m11.access.forgetBody"), confirmTitle: L.s("m11.access.forgetButton")) {
                Task { await model.access.forget() }
            } cancel: {
                model.access.dropAsk()
            }
        }
    }
}

struct RestoreDialog: View {
    let model: SettingsModel

    var body: some View {
        let restore = model.restore
        if let p = restore.preview {
            let applying = restore.phase == .applying
            DialogCard(.history, title: L.f("m11.restore.title", p.file), dismiss: restore.cancel, size: .lg, id: "restore") {
                ScrollView(.vertical) {
                    VStack(alignment: .leading, spacing: Space.lg) {
                        KitText([p.app, p.platform, p.when].filter { !$0.isEmpty }.joined(separator: ", "), .small, tone: .tertiary)
                        ForEach(p.sections) { section($0, applying: applying) }
                        if !p.github.isEmpty {
                            note(L.f("m11.restore.github", p.github.joined(separator: ", ")))
                        }
                        InlineNote(L.s("m11.restore.safety"), tone: .secondary, icon: .shield)
                        InlineNote(L.s("m11.restore.secrets"), tone: .status(.waiting), icon: .shield)
                        note(L.s("m11.restore.restart"))
                        if restore.done != nil { note(L.s("m11.restore.replacesPending")) }
                        if p.selectable.isEmpty { note(L.s("m11.restore.nothing")) }
                        if let key = restore.failure {
                            InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed)
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .frame(height: listHeight)
            } footer: {
                Spacer(minLength: 0)
                KitButton(L.s("action.cancel"), size: .md, disabled: applying, key: .cancel, id: "restore-cancel") { restore.cancel() }
                KitButton(L.s("m11.restore.ok"), variant: .danger, size: .md, disabled: applying || restore.selected.isEmpty, id: "restore-ok") {
                    Task { await restore.apply() }
                }
            }
        }
    }

    private func note(_ text: String) -> some View {
        KitText(text, .small, tone: .secondary, lines: 6)
    }

    private func section(_ s: RestoreSection, applying: Bool) -> some View {
        let restore = model.restore
        let title = "\(L.s("m11.restore.section.\(s.id)")) (\(s.count))"
        return VStack(alignment: .leading, spacing: Space.xxs) {
            KitCheckbox(title, id: "restore-\(s.id)", isOn: Binding(get: { restore.selected.contains(s.id) }, set: { _ in restore.toggle(s.id) }))
                .disabled(applying || s.support == .none)
            KitText(L.s("m11.restore.effect.\(s.id)"), .small, tone: .tertiary, lines: 3)
            if !s.missing.isEmpty {
                KitText(L.f("m11.restore.missing", String(s.missing.count), s.missing.prefix(3).map(model.shortPath).joined(separator: ", ")), .small, tone: .status(.waiting), lines: 4)
            }
        }
    }
}

struct BugReportDialog: View {
    let model: SettingsModel

    var body: some View {
        let bug = model.bug
        if let p = bug.preview {
            let busy = bug.busy != nil
            DialogCard(.exportFile, title: L.s("m11.bug.title"), dismiss: bug.close, size: .lg, id: "bug-report") {
                ScrollView(.vertical) {
                    VStack(alignment: .leading, spacing: Space.lg) {
                        KitText(L.s("m11.bug.explain"), .small, tone: .secondary, lines: 8)
                        heading(L.s("m11.bug.page"))
                        KitText(bug.page, .mono, tone: .secondary, lines: 12)
                            .textSelection(.enabled)
                        heading(L.f("m11.bug.files", String(p.items.count), bytes(p.total)))
                        VStack(alignment: .leading, spacing: Space.xxs) {
                            ForEach(p.items) { item in
                                HStack(spacing: Space.md) {
                                    KitText(item.name, .mono, tone: .secondary, truncation: .middle)
                                    Spacer(minLength: 0)
                                    KitText(bytes(item.bytes), .small, tone: .tertiary)
                                }
                            }
                        }
                        if p.over {
                            InlineNote(L.f("m11.bug.over", bytes(p.limit)), tone: .status(.waiting), icon: .waiting)
                        }
                        if let text = bug.copied { copiedText(text) }
                        if let key = bug.failure {
                            InlineNote(L.s(key), tone: .status(.error), icon: .toolFailed)
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .frame(height: listHeight)
            } footer: {
                Spacer(minLength: 0)
                KitButton(L.s("action.cancel"), size: .md, disabled: busy, key: .cancel, id: "bug-cancel") { bug.close() }
                KitButton(L.s("m11.bug.copy"), icon: .copy, size: .md, disabled: busy, id: "bug-copy") { model.copyBugReport() }
                KitButton(L.s("m11.bug.save"), variant: .primary, size: .md, disabled: busy, id: "bug-save") {
                    Task { await bug.save() }
                }
            }
        }
    }

    private func heading(_ text: String) -> some View {
        KitText(text, .label, tone: .tertiary).accessibilityAddTraits(.isHeader)
    }

    private func bytes(_ n: Int) -> String {
        ByteCountFormatter.string(fromByteCount: Int64(n), countStyle: .file)
    }

    private func copiedText(_ text: String) -> some View {
        let lines = text.split(separator: "\n", omittingEmptySubsequences: false)
        return VStack(alignment: .leading, spacing: Space.sm) {
            heading(L.f("m11.bug.copied", String(lines.count)))
            LazyVStack(alignment: .leading, spacing: 0) {
                ForEach(lines.indices, id: \.self) { i in
                    KitText(String(lines[i]), .mono, tone: .secondary, lines: 40)
                }
            }
            .textSelection(.enabled)
        }
    }
}

struct SetupDialog: View {
    let model: SettingsModel
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.settings, title: L.s("m11.setup.title"), dismiss: dismiss, size: .lg, id: "first-setup") {
            KitText(L.s("m11.setup.body"), .body, tone: .secondary, lines: 6)
            VStack(alignment: .leading, spacing: 0) { BridgeSetupRows(model: model) }
        } footer: {
            Spacer(minLength: 0)
            KitButton(L.s("m11.setup.later"), size: .md, key: .cancel, id: "first-setup-close", action: dismiss)
        }
    }
}
