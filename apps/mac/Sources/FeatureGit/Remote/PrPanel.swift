import SwiftUI
import OrreryBridge
import OrreryUI

struct PrPanel: View {
    @Bindable var model: RemoteModel

    var body: some View {
        switch model.pr {
        case .idle, .loading:
            ShimmerRows(count: 4)
        case .failed(let e):
            RemoteFailure(error: e, mask: model.mask) { Task { await model.load(ask: true) } }
        case .ready(let found):
            if let found { details(found) } else { none }
        }
    }

    private var none: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            KitText(L.f("m3.pr.none", model.branch ?? ""), .body, tone: .secondary, lines: 3)
            if let last = model.closedPr {
                KitText(L.f("m3.pr.lastClosed", last.number, last.title), .small, tone: .tertiary, lines: 3)
                KitButton(L.s("m3.pr.delBranch"), icon: .trash, variant: .danger, disabled: model.merging, id: "m3.pr.delBranch") { Task { await model.removeBranch() } }
            }
            KitButton(L.s("m3.create.open"), icon: .plus, variant: .primary, disabled: !model.canCreate, id: "m3.pr.create") { Task { await model.openCreate() } }
        }
    }

    @ViewBuilder private func details(_ pr: PullRequest) -> some View {
        let gate = MergeGate(pr)
        HStack(alignment: .top, spacing: Space.md) {
            VStack(alignment: .leading, spacing: Space.xs) {
                KitText("#" + String(pr.number) + " " + pr.title, .bodyStrong, lines: 3)
                KitText(L.f("m3.pr.branches", pr.head, pr.base), .monoSmall, tone: .secondary, lines: 2, truncation: .middle)
                RemoteStatusLabel(status: gate.status, text: L.s(gate.key))
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            KitButton(L.s("m3.open"), icon: .jump, variant: .ghost, disabled: RemoteText.web(pr.url) == nil, id: "m3.pr.web") { model.web(pr.url) }
        }
        Hairline()
        CiSection(model: model)
        Hairline()
        if gate == .closed {
            KitButton(L.s("m3.pr.delBranch"), icon: .trash, variant: .danger, disabled: model.merging, id: "m3.pr.delBranch") { Task { await model.removeBranch() } }
        } else {
            Segmented(MergeMethod.allCases.map { ($0, L.s($0.key)) }, selection: $model.method, label: L.s("m3.pr.mergeHead"), id: "m3.pr.method")
            KitCheckbox(L.s("m3.pr.deleteBranch"), id: "m3.pr.deleteBranch", isOn: $model.deleteBranch)
            KitButton(L.s("m3.pr.merge"), icon: .commit, variant: .primary, disabled: !model.canMerge, id: "m3.pr.merge") { Task { await model.merge() } }
        }
    }
}

struct CiSection: View {
    let model: RemoteModel

    var body: some View {
        switch model.ci {
        case .idle:
            RemoteStatusLabel(status: .idle, text: L.s(CiState.none.key))
        case .loading:
            ShimmerRows(count: 2)
        case .failed(let e):
            RemoteFailure(error: e, mask: model.mask) { Task { await model.load(ask: true) } }
        case .ready(let report):
            VStack(alignment: .leading, spacing: Space.sm) {
                RemoteStatusLabel(status: report.state.status, text: L.f("m3.ci.head", L.s(report.state.key)))
                ForEach(Array(report.runs.enumerated()), id: \.offset) { index, run in
                    HStack(spacing: Space.sm) {
                        KitIcon(Icon.status(run.state.status), size: .sm, tone: .status(run.state.status))
                        KitText(run.name, .small, truncation: .middle)
                        KitText(L.s(run.state.key), .caption, tone: .status(run.state.status)).fixedSize()
                        Spacer(minLength: Space.sm)
                        if run.jobId != nil {
                            KitButton(L.s("m3.log.open"), variant: .ghost, id: "m3.ci.log.\(index)") { Task { await model.openLog(run) } }
                        }
                        if run.url != nil {
                            IconButton(.jump, label: L.s("m3.open.web"), size: .sm, id: "m3.ci.web.\(index)") { model.web(run.url) }
                        }
                    }
                }
            }
        }
    }
}

struct CiLogPanel: View {
    let model: RemoteModel

    var body: some View {
        HStack(spacing: Space.sm) {
            IconButton(.chevronLeft, label: L.s("m3.back"), id: "m3.log.back") { model.closeLog() }
            KitText(model.logName, .smallStrong, truncation: .middle)
        }
        switch model.log {
        case .idle, .loading:
            ShimmerRows(count: 6)
        case .failed(let e):
            RemoteFailure(error: e, mask: model.mask) { model.closeLog() }
        case .ready(let log):
            if log.lines.isEmpty {
                KitText(L.s("m3.log.empty"), .small, tone: .secondary)
            } else {
                if log.cut { KitText(L.s("m3.log.cut"), .caption, tone: .tertiary) }
                LazyVStack(alignment: .leading, spacing: 0) {
                    ForEach(Array(log.lines.enumerated()), id: \.offset) { _, line in
                        KitText(line, .monoSmall, tone: .secondary, lines: nil)
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }
                .textSelection(.enabled)
            }
        }
    }
}
