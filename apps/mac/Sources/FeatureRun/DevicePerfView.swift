import SwiftUI
import OrreryBridge
import OrreryUI

struct DevicePerfView: View {
    @Bindable var model: DevicePerfModel
    let name: String
    let dismiss: () -> Void

    var body: some View {
        ZStack {
            DialogCard(.quota, title: ToolTitle.text("devPerf.button", name), dismiss: dismiss, size: .xl, id: "device-perf") {
                HStack(alignment: .bottom, spacing: Space.md) {
                    PkgField(text: $model.pkg, valid: model.pkg.isEmpty || model.pkgReady, id: "device-perf-pkg") { Task { await model.load() } }
                    KitButton(L.s("devtools.perf.measure"), icon: .quota, variant: .primary, disabled: !model.pkgReady || model.busy, id: "device-perf-measure") { Task { await model.measure() } }
                    KitButton(L.s("devtools.perf.cold"), icon: .run, disabled: !model.pkgReady || model.busy, id: "device-perf-cold") { Task { await model.cold() } }
                }
                status
                listArea
            } footer: {
                KitButton(L.s("devtools.perf.reset"), icon: .discard, disabled: !model.pkgReady || model.busy, id: "device-perf-reset") { model.pending = .reset }
                KitButton(L.s("devtools.perf.clear"), icon: .trash, variant: .danger, disabled: !model.pkgReady || model.busy, id: "device-perf-clear") { model.pending = .clear }
                ToolFooter(dismiss: dismiss, id: "device-perf")
            }
            if let p = model.pending { confirm(p) }
        }
        .task { if case .idle = model.state, model.pkgReady { await model.load() } }
    }

    @ViewBuilder private var status: some View {
        if let w = model.working {
            InlineNote(L.s("devtools.perf.working.\(w)"), tone: .status(.working), icon: .working).kitID("status", "device-perf-working")
        } else if let e = model.actionError {
            InlineNote(e, tone: .status(.error), icon: .error).kitID("status", "device-perf-action-error")
        } else if model.resetAt != nil {
            InlineNote(L.s("devtools.perf.resetDone"), tone: .status(.done), icon: .done).kitID("status", "device-perf-reset-done")
        }
    }

    @ViewBuilder private var listArea: some View {
        switch model.state {
        case .idle:
            EmptyState(.quota, title: L.s("devtools.perf.pick.title"), message: L.s("devtools.perf.pick.message"))
                .frame(height: DeviceToolLayout.bodyHeight / 2)
        case .loading:
            ToolLoading(rows: 5, id: "device-perf")
        case .failed(let m):
            ToolFailure(message: m, id: "device-perf") { Task { await model.load() } }
        case .ready(let samples):
            if samples.isEmpty {
                EmptyState(.quota, title: L.s("devtools.perf.empty.title"), message: L.s("devtools.perf.empty.message"))
                    .frame(height: DeviceToolLayout.bodyHeight / 2)
            } else {
                table(samples)
            }
        }
    }

    private func table(_ samples: [PerfSample]) -> some View {
        VStack(alignment: .leading, spacing: Space.md) {
            if model.trend.count > 1 {
                HStack(spacing: Space.md) {
                    KitText(L.s("devtools.perf.trend"), .small, tone: .secondary)
                    KitSparkline(name: "device-perf-trend", values: model.trend, width: 160, height: 28)
                }
            }
            ScrollView(.vertical) {
                Card(spacing: 0) {
                    ForEach(samples) { s in row(s) }
                }
            }
            .frame(maxHeight: DeviceToolLayout.bodyHeight)
        }
        .kitID("list", "device-perf-samples")
    }

    private func row(_ s: PerfSample) -> some View {
        HStack(spacing: Space.md) {
            KitText(ToolFormat.time(s.at), .small, tone: .secondary).frame(width: DeviceToolLayout.timeColumn, alignment: .leading)
            Chip(L.s("devtools.perf.kind.\(s.kind)"), icon: s.kind == "cold" ? .run : .quota, tone: .secondary)
            Spacer(minLength: 0)
            if s.kind == "cold" {
                KitText(ToolFormat.millis(s.coldMs), .small)
                if let l = s.launchState { Chip(l, tone: .tertiary) }
            } else {
                KitText(L.f("devtools.perf.jank", s.jankyPct.map { String(format: "%.1f", $0) } ?? "-"), .small, tone: jankTone(s.jankyPct))
                KitText(L.f("devtools.perf.p90", ToolFormat.millis(s.p90)), .small, tone: .secondary)
                KitText(L.f("devtools.perf.memory", ToolFormat.kb(s.totalPss)), .small, tone: .secondary)
            }
        }
        .frame(minHeight: Size.row)
        .padding(.horizontal, Space.md)
        .accessibilityElement(children: .combine)
    }

    private func jankTone(_ pct: Double?) -> Tone {
        guard let pct else { return .tertiary }
        return pct >= 10 ? .status(.error) : pct >= 3 ? .status(.waiting) : .status(.done)
    }

    @ViewBuilder private func confirm(_ p: DevicePerfModel.Pending) -> some View {
        switch p {
        case .reset:
            ConfirmCard(.discard, title: L.s("devtools.perf.reset.title"), message: L.s("devtools.perf.reset.message"), confirmTitle: L.s("devtools.perf.reset.confirm"), destructive: false, confirm: { Task { await model.confirm() } }, cancel: { model.pending = nil })
        case .clear:
            ConfirmCard(.trash, title: L.s("devtools.perf.clear.title"), message: L.f("devtools.perf.clear.message", model.pkg), confirmTitle: L.s("devtools.perf.clear.confirm"), confirm: { Task { await model.confirm() } }, cancel: { model.pending = nil })
        }
    }
}
