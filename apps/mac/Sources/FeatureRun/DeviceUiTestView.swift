import SwiftUI
import OrreryBridge
import OrreryUI

struct DeviceUiTestView: View {
    @Bindable var model: DeviceUiTestModel
    let name: String
    let dismiss: () -> Void

    var body: some View {
        ZStack {
            DialogCard(.sliders, title: ToolTitle.text("deviceTools.uiTest.button", name), dismiss: dismiss, size: .lg, id: "device-ui-test") {
                PkgField(text: $model.pkg, valid: model.pkgValid, id: "device-ui-test-pkg") { Task { await model.load() } }
                bodyView
                if let e = model.actionError { InlineNote(e, tone: .status(.error), icon: .error).kitID("status", "device-ui-test-action-error") }
            } footer: {
                KitButton(L.s("devtools.ui.restore"), icon: .discard, variant: .danger, disabled: model.working || model.state.value == nil, id: "device-ui-test-restore") { model.confirmRestore = true }
                Spacer(minLength: Space.md)
                KitButton(L.s("devtools.reload"), icon: .refresh, disabled: model.state.isLoading || !model.pkgValid, id: "device-ui-test-reload") { Task { await model.load() } }
                KitButton(L.s("action.close"), size: .md, key: .cancel, id: "device-ui-test-close", action: dismiss)
            }
            if model.confirmRestore {
                ConfirmCard(.discard, title: L.s("devtools.ui.restore.title"), message: L.s("devtools.ui.restore.message"), confirmTitle: L.s("devtools.ui.restore.confirm"), confirm: { Task { await model.restoreAll() } }, cancel: { model.confirmRestore = false })
            }
        }
        .task { if case .idle = model.state { await model.load() } }
    }

    @ViewBuilder private var bodyView: some View {
        switch model.state {
        case .idle, .loading:
            ToolLoading(rows: 4, id: "device-ui-test")
        case .failed(let m):
            ToolFailure(message: m, id: "device-ui-test") { Task { await model.load() } }
        case .ready(let s):
            controls(s)
        }
    }

    private func controls(_ s: UiTestState) -> some View {
        VStack(alignment: .leading, spacing: Space.lg) {
            if let sdk = s.sdk { KitText(L.f("devtools.ui.sdk", sdk), .caption, tone: .tertiary) }
            KitToggle(L.s("devtools.ui.dark"), id: "device-ui-test-dark", showsLabel: true, isOn: Binding(get: { s.night == "yes" }, set: { v in Task { await model.set(.night(dark: v)) } }))
                .disabled(model.working)
            KitToggle(L.s("devtools.ui.animationsOff"), id: "device-ui-test-animations", showsLabel: true, isOn: Binding(get: { s.animationsOff }, set: { v in Task { await model.set(.animations(off: v)) } }))
                .disabled(model.working)
            VStack(alignment: .leading, spacing: Space.xs) {
                KitText(L.s("devtools.ui.font"), .small, tone: .secondary)
                Segmented(DeviceUiTestModel.fontScales.map { ($0, L.f("devtools.ui.fontValue", Int(($0 * 100).rounded()))) }, selection: Binding(get: { s.fontScale }, set: { v in Task { await model.set(.fontScale(v)) } }), disabled: model.working ? Set(DeviceUiTestModel.fontScales) : [], label: L.s("devtools.ui.font"), id: "device-ui-test-font")
            }
            Hairline()
            densityRow(s)
            localeRow(s)
            changed(s)
        }
        .kitID("panel", "device-ui-test-controls")
    }

    private func densityRow(_ s: UiTestState) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            info(L.s("devtools.ui.density"), density(s))
            HStack(spacing: Space.md) {
                KitTextField(L.f("devtools.ui.densityPlaceholder", UiInput.densityRange.lowerBound, UiInput.densityRange.upperBound), text: $model.densityText, id: "device-ui-test-density") { Task { await model.applyDensity() } }
                    .frame(width: DeviceToolLayout.densityField)
                KitButton(L.s("devtools.ui.apply"), disabled: model.working || model.densityValue == nil, id: "device-ui-test-density-apply") { Task { await model.applyDensity() } }
                KitButton(L.s("devtools.ui.densityReset"), icon: .undo, disabled: model.working || s.densityOverride == nil, id: "device-ui-test-density-reset") { Task { await model.resetDensity() } }
            }
        }
    }

    private func localeRow(_ s: UiTestState) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            info(L.s("devtools.ui.locale"), s.localeSupported ? (s.localeCurrent ?? "-") : L.s("devtools.ui.localeNeedsPkg"))
            if s.localeSupported {
                HStack(spacing: Space.md) {
                    KitTextField(L.s("devtools.ui.localePlaceholder"), text: $model.localeText, id: "device-ui-test-locale") { Task { await model.applyLocale() } }
                        .frame(width: DeviceToolLayout.densityField)
                    KitButton(L.s("devtools.ui.apply"), disabled: model.working || !model.canSetLocale, id: "device-ui-test-locale-apply") { Task { await model.applyLocale() } }
                }
                if !model.localeOk { KitText(L.s("devtools.ui.localeInvalid"), .caption, tone: .status(.error)) }
            }
        }
    }

    private func density(_ s: UiTestState) -> String {
        if let o = s.densityOverride, let p = s.densityPhysical { return L.f("devtools.ui.densityOverride", ToolInt.safe(o), ToolInt.safe(p)) }
        if let p = s.densityPhysical { return L.f("devtools.ui.densityValue", ToolInt.safe(p)) }
        return "-"
    }

    private func info(_ label: String, _ value: String) -> some View {
        HStack(spacing: Space.md) {
            KitText(label, .small, tone: .secondary).frame(width: DeviceToolLayout.labelColumn, alignment: .leading)
            KitText(value, .small)
        }
    }

    @ViewBuilder private func changed(_ s: UiTestState) -> some View {
        if s.changed.isEmpty {
            HStack(spacing: Space.xs) {
                KitIcon(.done, size: .sm, tone: .status(.done))
                KitText(L.s("devtools.ui.unchanged"), .small, tone: .status(.done))
            }
            .accessibilityElement(children: .combine)
        } else {
            HStack(spacing: Space.xs) {
                KitIcon(.waiting, size: .sm, tone: .status(.waiting))
                KitText(L.f("devtools.ui.changed", s.changed.joined(separator: ", ")), .small, tone: .status(.waiting), lines: 2)
            }
            .accessibilityElement(children: .combine)
        }
    }
}
