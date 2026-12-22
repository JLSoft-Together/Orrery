import SwiftUI
import OrreryBridge
import OrreryUI

struct BuildCheckDialog: View {
    @Bindable var model: BuildCheckModel
    let dismiss: () -> Void

    var body: some View {
        ZStack {
            DialogCard(.check, title: HostL10n.t("buildCheck.title"), dismiss: dismiss, size: .lg, id: "run-build") {
                Segmented(tabs, selection: Binding(get: { model.tab }, set: { t in Task { await model.show(t) } }))
                body(for: model.tab)
                if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
            } footer: {
                footer
            }
            if model.confirmSkip {
                ConfirmCard(
                    .shield, title: HostL10n.t("buildCheck.skip"), message: L.f("m5.build.skipBody", model.checked["entry"]?.text("name") ?? ""),
                    confirmTitle: HostL10n.t("buildCheck.skip"), confirm: { Task { await model.skip() } }, cancel: { model.confirmSkip = false }
                )
            }
        }
    }

    private var tabs: [(BuildTab, String)] {
        var out = [(BuildTab.result, HostL10n.t("buildCheck.tabResult")), (.history, L.s("m5.build.history"))]
        if model.compared != .null || model.tab == .compare { out.append((.compare, HostL10n.t("buildCheck.tabHistory"))) }
        return out
    }

    @ViewBuilder private func body(for tab: BuildTab) -> some View {
        switch tab {
        case .result:
            if model.working && model.checked == .null {
                ShimmerRows(count: 5).frame(height: Size.runLog)
            } else {
                RunDialogScroll {
                    if let p = model.path { KitText(p, .caption, tone: .tertiary, truncation: .middle) }
                    let rows = BuildFormat.checkRows(model.checked)
                    if rows.isEmpty { KitText(L.s("m5.build.empty"), .small, tone: .tertiary, lines: 3) }
                    ForEach(rows) { RunInfoRow($0) }
                }
            }
        case .history:
            switch model.history {
            case .idle, .loading:
                ShimmerRows(count: 5).frame(height: Size.runLog)
            case .failed:
                RunDialogScroll { EmptyView() }
            case .ready(let entries):
                RunDialogScroll {
                    if !model.machine.isEmpty { KitText(HostL10n.t("buildCompare.machine", ["machine": model.machine]), .caption, tone: .tertiary, lines: 2) }
                    if entries.isEmpty { KitText(HostL10n.t("buildCompare.empty"), .small, tone: .tertiary) }
                    ForEach(BuildFormat.historyRows(entries)) { row in
                        RunInfoRow(row) {
                            KitToggle(L.s("m5.build.pickRow"), isOn: Binding(get: { model.picked.contains(row.id) }, set: { _ in model.toggle(row.id) }))
                        }
                    }
                }
            }
        case .compare:
            if model.working {
                ShimmerRows(count: 5).frame(height: Size.runLog)
            } else {
                RunDialogScroll {
                    if model.compared.flag("filesPartial") { InlineNote(HostL10n.t("buildCompare.partial"), tone: .status(.waiting), icon: .waiting) }
                    ForEach(BuildFormat.buildCompareRows(model.compared)) { RunInfoRow($0) }
                }
            }
        }
    }

    @ViewBuilder private var footer: some View {
        switch model.tab {
        case .result:
            KitButton(HostL10n.t("buildCheck.recheck"), icon: .refresh, disabled: model.path == nil || model.working) { Task { await model.check(cached: false) } }
            if model.canSkip { KitButton(HostL10n.t("buildCheck.skip"), icon: .shield, variant: .danger) { model.confirmSkip = true } }
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
            KitButton(HostL10n.t("buildCheck.pick"), icon: .folder, variant: .primary, size: .md, disabled: model.working) { Task { await model.pick() } }
        case .history:
            KitButton(L.s("m5.cfg.reload"), icon: .refresh, disabled: model.working) { Task { await model.loadHistory() } }
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
            KitButton(HostL10n.t("buildCheck.tabHistory"), icon: .diff, variant: .primary, size: .md, disabled: !model.canCompare) { Task { await model.compare() } }
        case .compare:
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
        }
    }
}

struct ApkCompareDialog: View {
    let model: ApkCompareModel
    let dismiss: () -> Void

    var body: some View {
        DialogCard(.diff, title: L.s("m5.apk.title"), dismiss: dismiss, size: .lg, id: "run-apk") {
            VStack(alignment: .leading, spacing: Space.xs) {
                KitText("\(HostL10n.t("buildCompare.older")): \(model.older ?? L.s("m5.apk.none"))", .small, tone: .secondary, truncation: .middle)
                KitText("\(HostL10n.t("buildCompare.newer")): \(model.newer ?? L.s("m5.apk.none"))", .small, tone: .secondary, truncation: .middle)
            }
            if model.working {
                ShimmerRows(count: 5).frame(height: Size.runLog)
            } else {
                RunDialogScroll {
                    if model.rows.isEmpty && model.error == nil { KitText(L.s("m5.apk.empty"), .small, tone: .tertiary, lines: 3) }
                    ForEach(model.rows) { RunInfoRow($0) }
                }
            }
            if let e = model.error { InlineNote(e, tone: .status(.error), icon: .error) }
        } footer: {
            KitButton(L.s("m5.retry"), icon: .refresh, disabled: !model.ready || model.working) { Task { await model.compare() } }
            KitButton(L.s("m5.apk.swap"), disabled: !model.ready || model.working) { Task { await model.swap() } }
            Spacer(minLength: 0)
            KitButton(L.s("action.close"), size: .md, action: dismiss)
            KitButton(L.s("m5.apk.pickOld"), icon: .folder, size: .md, disabled: model.working) { Task { await model.pick(.older) } }
            KitButton(L.s("m5.apk.pickNew"), icon: .folder, variant: .primary, size: .md, disabled: model.working) { Task { await model.pick(.newer) } }
        }
    }
}
