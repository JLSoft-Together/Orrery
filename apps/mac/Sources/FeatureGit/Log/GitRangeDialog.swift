import SwiftUI
import OrreryBridge
import OrreryUI

struct GitRangeDialog: View {
    let model: GitRangeModel
    let pick: (String) -> Void

    var body: some View {
        if model.open {
            DialogCard(.branch, title: L.s("m12.range.title"), dismiss: { model.close() }, size: .xl, id: "git.range") {
                content.frame(height: Size.row * 12, alignment: .top)
            } footer: {
                KitButton(L.s("m3.reload"), icon: .refresh, variant: .ghost, disabled: model.phase == .loading, id: "git.range.reload") { Task { await model.load() } }
                Spacer(minLength: Space.md)
                KitButton(L.s("action.close"), variant: .ghost, key: .cancel) { model.close() }
            }
        }
    }

    @ViewBuilder private var content: some View {
        switch model.phase {
        case .idle, .loading:
            ShimmerRows(count: 6)
        case .noUpstream:
            EmptyState(.branch, title: L.s("m12.range.noUpstream"), message: L.s("m12.range.noUpstreamHint"))
        case .failed:
            VStack(spacing: Space.md) {
                EmptyState(.error, title: L.s("log.error.failed"), message: "")
                KitButton(L.s("log.table.retry"), id: "git.range.retry") { Task { await model.load() } }
            }
        case .ready(let lists):
            VStack(alignment: .leading, spacing: Space.sm) {
                KitText(L.f("m12.range.against", lists.upstream), .caption, tone: .tertiary, lines: 2)
                ScrollView {
                    VStack(alignment: .leading, spacing: Space.md) {
                        section(L.f("m12.range.incoming", lists.incoming.count), .down, lists.incoming)
                        section(L.f("m12.range.outgoing", lists.outgoing.count), .up, lists.outgoing)
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
            }
        }
    }

    @ViewBuilder private func section(_ title: String, _ icon: Icon, _ commits: [GitRangeCommit]) -> some View {
        HStack(spacing: Space.sm) {
            KitIcon(icon, size: .sm, tone: .secondary)
            KitText(title, .bodyStrong)
        }
        if commits.isEmpty { KitText(L.s("m12.range.none"), .small, tone: .tertiary) }
        ForEach(commits) { c in
            Button { pick(c.hash) } label: {
                HStack(spacing: Space.md) {
                    KitText(String(c.hash.prefix(8)), .monoSmall, tone: .accent).fixedSize()
                    KitText(model.mask(c.subject), .small, truncation: .tail)
                        .frame(maxWidth: .infinity, alignment: .leading)
                    KitText(c.author, .caption, tone: .tertiary).frame(maxWidth: Size.row * 5, alignment: .trailing)
                    KitText(c.time.formatted(date: .numeric, time: .omitted), .caption, tone: .tertiary).fixedSize()
                }
                .frame(height: Size.row)
                .contentShape(Rectangle())
            }
            .buttonStyle(.plain)
            .focusEffectDisabled()
            .kitFocusable(outline: KitShape.control) { pick(c.hash) }
            .accessibilityLabel([String(c.hash.prefix(8)), model.mask(c.subject), c.author].joined(separator: ", "))
        }
    }
}
