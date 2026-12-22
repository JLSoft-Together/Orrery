import SwiftUI
import OrreryBridge
import OrreryUI

struct IssuesPanel: View {
    let model: RemoteModel

    var body: some View {
        switch model.issue {
        case .idle: list
        case .loading:
            back
            ShimmerRows(count: 5)
        case .failed(let e):
            back
            RemoteFailure(error: e, mask: model.mask) { model.closeIssue() }
        case .ready(let issue):
            back
            detail(issue)
        }
    }

    private var back: some View {
        KitButton(L.s("m3.back"), icon: .chevronLeft, variant: .ghost, id: "m3.issue.back") { model.closeIssue() }
    }

    @ViewBuilder private var list: some View {
        switch model.issues {
        case .idle, .loading:
            ShimmerRows(count: 5)
        case .failed(let e):
            RemoteFailure(error: e, mask: model.mask) { Task { await model.loadIssues() } }
        case .ready(let rows):
            if rows.isEmpty {
                EmptyState(.done, title: L.s("m3.issues.empty"), message: model.root)
            } else {
                LazyVStack(alignment: .leading, spacing: Space.sm) {
                    ForEach(rows) { row in
                        HStack(spacing: Space.sm) {
                            VStack(alignment: .leading, spacing: Space.xxs) {
                                KitText("#" + String(row.number) + " " + model.mask(row.title), .small, lines: 2)
                                let meta = ([row.author].compactMap { $0 } + row.labels).joined(separator: ", ")
                                if !meta.isEmpty { KitText(meta, .caption, tone: .tertiary) }
                            }
                            .frame(maxWidth: .infinity, alignment: .leading)
                            KitButton(L.s("m3.issues.view"), variant: .ghost, id: "m3.issue.\(row.number)") { Task { await model.openIssue(row.number) } }
                        }
                    }
                }
            }
        }
    }

    @ViewBuilder private func detail(_ issue: IssueDetail) -> some View {
        HStack(alignment: .top, spacing: Space.md) {
            VStack(alignment: .leading, spacing: Space.xs) {
                KitText("#" + String(issue.number) + " " + model.mask(issue.title), .bodyStrong, lines: 3)
                if !issue.labels.isEmpty { KitText(issue.labels.joined(separator: ", "), .caption, tone: .tertiary, lines: 2) }
            }
            .frame(maxWidth: .infinity, alignment: .leading)
            KitButton(L.s("m3.open"), icon: .jump, variant: .ghost, disabled: RemoteText.web(issue.url) == nil, id: "m3.issue.web") { model.web(issue.url) }
        }
        Hairline()
        KitText(issue.body.isEmpty ? L.s("m3.issues.noBody") : model.mask(issue.body), .body, tone: .secondary, lines: nil)
            .textSelection(.enabled)
            .frame(maxWidth: .infinity, alignment: .leading)
        if issue.cut { KitText(L.s("m3.issues.cut"), .caption, tone: .tertiary) }
    }
}
