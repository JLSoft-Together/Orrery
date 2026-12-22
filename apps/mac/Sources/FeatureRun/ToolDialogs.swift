import SwiftUI
import OrreryBridge
import OrreryUI

struct RunToolFailure: View {
    let error: ChannelError
    let retry: () -> Void

    var body: some View {
        RunDialogScroll {
            InlineNote(error.shown, tone: .status(.error), icon: .error)
            KitButton(L.s("m5.retry"), icon: .refresh, action: retry)
        }
    }
}

struct ToolchainDialog: View {
    @Bindable var model: ToolchainModel
    let dismiss: () -> Void

    var body: some View {
        ZStack {
            DialogCard(.tool, title: L.s("run.tc.title"), dismiss: dismiss, size: .lg, id: "run-toolchain") {
                Segmented([("flutter", L.s("run.tc.tab.flutter")), ("android", L.s("run.tc.tab.android"))], selection: Binding(get: { model.kind }, set: { k in Task { await model.pick(k) } }))
                KitText(L.s("run.tc.hint"), .caption, tone: .tertiary, lines: 2)
                content
                FieldGroup(L.s("run.tc.field")) {
                    KitTextField(L.s("run.tc.field"), text: $model.path, onSubmit: { model.requestSet() })
                    if model.canClear { KitButton(L.s("run.tc.clear"), icon: .trash) { Task { await model.clear() } } }
                }
                if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
            } footer: {
                KitButton(L.s("run.tc.recheck"), icon: .refresh, disabled: model.checks.isLoading) { Task { await model.load() } }
                Spacer(minLength: 0)
                KitButton(L.s("action.close"), size: .md, action: dismiss)
                KitButton(L.s("run.tc.set"), icon: .folder, variant: .primary, size: .md, disabled: !model.canSet) { model.requestSet() }
            }
            if let path = model.confirmSet {
                ConfirmCard(
                    .tool, title: L.s("run.tc.setTitle"), message: RunText.t("run.tc.setBody", ["path": path]),
                    confirmTitle: L.s("run.tc.set"), destructive: false,
                    confirm: { Task { await model.confirm() } }, cancel: { model.confirmSet = nil }
                )
            }
        }
    }

    @ViewBuilder private var content: some View {
        switch model.checks {
        case .idle, .loading:
            ShimmerRows(count: 6).frame(height: Size.runLog)
        case .failed(let e):
            RunToolFailure(error: e) { Task { await model.load() } }
        case .ready(let checks):
            RunDialogScroll {
                SectionLabel(L.s("run.tc.sdk"))
                sdk("run.tc.flutterSdk", model.settings.flutterSdk)
                sdk("run.tc.androidSdk", model.settings.androidSdk)
                sdk("run.tc.jdk", model.settings.jdk)
                ForEach(model.settings.overrides, id: \.0) { dir, path in
                    RunInfoRow(RunInfo(id: dir, title: dir, detail: path, meta: L.s("run.tc.override")))
                }
                SectionLabel(L.s(model.kind == "android" ? "run.tc.tab.android" : "run.tc.tab.flutter"))
                if checks.isEmpty { KitText(L.s("run.tc.emptyBody"), .small, tone: .tertiary) }
                ForEach(checks) { RunInfoRow($0) }
            }
        }
    }

    private func sdk(_ key: String, _ value: String?) -> some View {
        RunInfoRow(RunInfo(id: key, title: L.s(key), detail: value ?? L.s("run.tc.auto")))
    }
}

struct ScriptsDialog: View {
    let model: ScriptsModel
    let actions: RunActions
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.terminal, title: L.s("run.scripts.title"), dismiss: dismiss, size: .lg, id: "run-scripts") {
            KitText(L.s("run.scripts.hint"), .caption, tone: .tertiary, lines: 2)
            content
            if let n = model.note { InlineNote(n, tone: .status(.waiting), icon: .waiting) }
        } footer: {
            KitButton(L.s("run.scripts.rescan"), icon: .refresh, disabled: model.groups.isLoading) { Task { await model.load() } }
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
        }
    }

    @ViewBuilder private var content: some View {
        switch model.groups {
        case .idle, .loading:
            ShimmerRows(count: 6).frame(height: Size.runLog)
        case .failed(let e):
            RunToolFailure(error: e) { Task { await model.load() } }
        case .ready(let groups):
            RunDialogScroll {
                if model.total == 0 { KitText(RunText.t("run.scripts.emptyBody", ["root": model.root]), .small, tone: .tertiary, lines: 3) }
                ForEach(groups) { g in
                    SectionLabel(g.source)
                    ForEach(g.items) { s in row(s) }
                }
            }
        }
    }

    private func row(_ s: ScriptItem) -> some View {
        RunInfoRow(RunInfo(id: s.id, title: s.name, detail: SecretMask.command(s.run), meta: s.detail)) {
            KitButton(L.s("run.scripts.paste"), icon: .send, disabled: !s.pastable) {
                model.paste(s) { text in
                    dismiss()
                    actions.paste(text)
                }
            }
            KitButton(L.s("run.scripts.open"), icon: .file, disabled: s.file == nil) {
                guard let path = model.openPath(s) else { return }
                dismiss()
                actions.openFile(path, 1)
            }
        }
    }
}

struct EnvDialog: View {
    let model: EnvModel
    let actions: RunActions
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.shield, title: L.s("run.envf.title"), dismiss: dismiss, size: .lg, id: "run-env") {
            KitText(L.s("run.envf.hint"), .caption, tone: .tertiary, lines: 2)
            content
            if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
        } footer: {
            KitButton(L.s("run.envf.recheck"), icon: .refresh, disabled: model.files.isLoading) { Task { await model.load() } }
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
            KitButton(L.s("run.envf.agent"), icon: .send, variant: .primary, size: .md, disabled: model.prompt == nil) {
                guard let p = model.prompt else { return }
                dismiss()
                actions.paste(p)
            }
        }
    }

    @ViewBuilder private var content: some View {
        switch model.files {
        case .idle, .loading:
            ShimmerRows(count: 6).frame(height: Size.runLog)
        case .failed(let e):
            RunToolFailure(error: e) { Task { await model.load() } }
        case .ready(let files):
            HStack(spacing: Space.md) {
                Chip("\(L.s("run.envf.template")): \(model.template ?? "-")", icon: .file)
                Chip("\(L.s("run.envf.missing")): \(model.count("missing"))", icon: .error, tone: .status(.error))
                Chip("\(L.s("run.envf.empty")): \(model.count("empty"))", icon: .waiting, tone: .status(.waiting))
            }
            RunDialogScroll {
                if files.isEmpty { KitText(L.s("run.envf.emptyBody"), .small, tone: .tertiary, lines: 3) }
                ForEach(files) { f in
                    SectionLabel(f.name)
                    if let e = f.error {
                        RunInfoRow(RunInfo(id: f.name, title: f.name, detail: e, look: .fail, status: L.s("run.envf.unreadable")))
                    }
                    ForEach(f.rows) { r in row(r) }
                }
            }
        }
    }

    private func row(_ r: EnvKeyRow) -> some View {
        RunInfoRow(info(r)) {
            if r.revealable {
                if model.value(r) != nil {
                    KitButton(L.s("run.envf.hide")) { model.forget() }
                } else {
                    KitButton(L.s("run.envf.reveal")) { Task { await model.reveal(r) } }
                }
            }
            KitButton(L.s("run.envf.open"), icon: .file) {
                dismiss()
                actions.openFile(RunText.join(model.root, r.file), r.line ?? 1)
            }
        }
    }

    private func info(_ r: EnvKeyRow) -> RunInfo {
        let look: RunInfo.Look = r.status == "ok" ? .ok : r.status == "empty" ? .warn : r.status == "missing" ? .fail : .unknown
        let key = r.status == "ok" ? "run.envf.ok" : r.status == "empty" ? "run.envf.empty" : r.status == "missing" ? "run.envf.missing" : "run.envf.extra"
        return RunInfo(id: r.id, title: r.key, detail: model.display(r), meta: r.line.map { "L\($0)" } ?? "", look: look, status: L.s(key))
    }
}

struct I18nDialog: View {
    let model: I18nModel
    let actions: RunActions
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.globe, title: L.s("run.i18n.title"), dismiss: dismiss, size: .lg, id: "run-i18n") {
            KitText(L.s(model.truncated ? "run.i18n.truncated" : "run.i18n.hint"), .caption, tone: .tertiary, lines: 2)
            content
            if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
        } footer: {
            KitButton(L.s("run.i18n.rescan"), icon: .refresh, disabled: model.sets.isLoading) { Task { await model.load() } }
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
        }
    }

    @ViewBuilder private var content: some View {
        switch model.sets {
        case .idle, .loading:
            ShimmerRows(count: 6).frame(height: Size.runLog)
        case .failed(let e):
            RunToolFailure(error: e) { Task { await model.load() } }
        case .ready(let sets):
            HStack(spacing: Space.md) {
                Chip("\(L.s("run.i18n.locales")): \(model.localeCount)", icon: .globe)
                Chip("\(L.s("run.i18n.gaps")): \(model.gapCount)", icon: .waiting, tone: .status(.waiting))
                Chip("\(L.s("run.i18n.missingTotal")): \(model.missingTotal)", icon: .error, tone: .status(.error))
            }
            RunDialogScroll {
                if sets.isEmpty { KitText(L.s("run.i18n.emptyBody"), .small, tone: .tertiary, lines: 3) }
                ForEach(sets) { s in
                    SectionLabel(RunText.t("run.i18n.group", ["kind": s.kind, "dir": s.dir, "base": s.base, "keys": "\(s.baseKeys)"]))
                    ForEach(s.locales) { l in row(s, l) }
                }
            }
        }
    }

    private func row(_ s: LocaleSetRows, _ l: LocaleRow) -> some View {
        let counts = RunText.t("run.i18n.counts", ["missing": "\(l.missingCount)", "extra": "\(l.extraCount)", "same": "\(l.sameCount)"])
        return RunInfoRow(RunInfo(id: l.id, title: l.locale, detail: l.file, meta: counts, look: l.look, status: L.s(l.statusKey))) {
            KitButton(L.s("run.i18n.agent"), icon: .send, disabled: l.missingCount == 0) {
                dismiss()
                actions.paste(model.prompt(s, l))
            }
            KitButton(L.s("run.i18n.open"), icon: .file, disabled: l.file.isEmpty) {
                guard let path = model.openPath(l) else { return }
                dismiss()
                actions.openFile(path, 1)
            }
        }
    }
}

struct LibsDialog: View {
    @Bindable var model: LibsModel
    let actions: RunActions
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.devtools, title: L.s("run.libs.title"), dismiss: dismiss, size: .lg, id: "run-libs") {
            KitText(L.s("run.libs.hint"), .caption, tone: .tertiary, lines: 2)
            FieldGroup(L.s("run.libs.field")) {
                KitTextField(L.s("run.libs.field"), text: $model.path, onSubmit: { Task { await model.check() } })
            }
            content
            if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
        } footer: {
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
            KitButton(L.s("run.libs.agent"), icon: .send, size: .md, disabled: model.prompt == nil || model.working) {
                guard let p = model.prompt else { return }
                dismiss()
                actions.paste(p)
            }
            KitButton(L.s("run.libs.check"), icon: .refresh, variant: .primary, size: .md, disabled: !model.canCheck) { Task { await model.check() } }
        }
    }

    @ViewBuilder private var content: some View {
        if model.working && model.rows.isEmpty {
            ShimmerRows(count: 6).frame(height: Size.runLog)
        } else {
            HStack(spacing: Space.md) {
                Chip("\(L.s("run.libs.total")): \(model.rows.count)", icon: .list)
                Chip("\(L.s("run.libs.outdated")): \(model.outdated)", icon: .waiting, tone: .status(.waiting))
                Chip("\(L.s("run.libs.vulnerable")): \(model.vulnerable)", icon: .error, tone: .status(.error))
                if model.working { Shimmer(width: Size.button) }
            }
            RunDialogScroll {
                if model.rows.isEmpty { KitText(L.s("run.libs.emptyBody"), .small, tone: .tertiary, lines: 3) }
                ForEach(model.rows) { r in
                    RunInfoRow(RunInfo(id: "\(r.id)", title: r.name, detail: r.detail, meta: r.section, look: r.look, status: r.label)) {
                        KitButton(L.s("run.libs.page"), icon: .integrations, disabled: r.page == nil) { _ = BrowserLink.open(r.page ?? "") }
                    }
                }
            }
        }
    }
}
