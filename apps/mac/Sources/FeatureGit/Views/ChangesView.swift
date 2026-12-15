import SwiftUI
import OrreryBridge
import OrreryUI

public struct ChangesView: View {
    let model: ChangesModel
    let review: (() -> Void)?

    public init(model: ChangesModel, review: (() -> Void)?) {
        self.model = model
        self.review = review
    }

    public var body: some View {
        VStack(spacing: 0) {
            toolbar
            content.frame(maxWidth: .infinity, maxHeight: .infinity)
        }
        .kitSurface(.surface)
        .task { await model.load() }
    }

    private var toolbar: some View {
        HStack(spacing: Space.md) {
            KitIcon(.diff, size: .md, tone: .secondary)
            KitText(L.f("changes.count", model.files.count), .smallStrong)
            if model.added + model.removed > 0 {
                KitText("+\(model.added)", .monoSmall, tone: .status(.done))
                KitText("-\(model.removed)", .monoSmall, tone: .status(.error))
            }
            KitText(model.repo, .small, tone: .tertiary, truncation: .middle)
            Spacer(minLength: Space.md)
            IconButton(.refresh, label: L.s("changes.refresh")) { Task { await model.load() } }
            if let review {
                KitButton(L.s("changes.review"), icon: .codex, disabled: model.files.isEmpty, action: review)
                    .help(L.s("changes.review.help"))
            }
        }
        .padding(.horizontal, Space.lg)
        .frame(height: Size.paneHead)
        .hairline(.bottom)
    }

    @ViewBuilder private var content: some View {
        switch model.phase {
        case .loading:
            ShimmerRows().padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
        case .empty:
            EmptyState(.done, title: L.s("changes.empty.title"), message: L.s("changes.empty.message"))
        case .failed(let f):
            EmptyState(.error, title: L.s("changes.failed"), message: L.s(f.messageKey)) {
                KitButton(L.s("action.retry"), icon: .refresh) { Task { await model.load() } }
            }
        case .ready:
            HStack(spacing: 0) {
                KitList(model.files) { f in fileRow(f) }
                    .padding(Space.sm)
                    .frame(width: Size.changesList)
                    .hairline(.trailing)
                diff.frame(maxWidth: .infinity, maxHeight: .infinity)
            }
        }
    }

    private func fileRow(_ f: GitFileChange) -> some View {
        let name = (f.path as NSString).lastPathComponent
        let dir = (f.path as NSString).deletingLastPathComponent
        return ListRow(name, selected: model.selected == f.path, onTap: { Task { await model.select(f.path) } }) {
            Tag(f.kind.letter, tone: ChangesModel.tone(f.kind), mono: true)
                .accessibilityLabel(L.s("git.kind.\(f.kind.rawValue)"))
        } trailing: {
            if !dir.isEmpty { KitText(dir, .caption, tone: .tertiary, truncation: .head) }
        }
        .help(f.oldPath.map { "\($0) -> \(f.path)" } ?? f.path)
    }

    @ViewBuilder private var diff: some View {
        if model.rows.isEmpty {
            if model.diffLoading {
                ShimmerRows().padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
            } else {
                EmptyState(.file, title: L.s("changes.noDiff.title"), message: L.s("changes.noDiff.message"))
            }
        } else {
            CodeLines(model.rows, twoGutters: true).kitSurface(.sunken)
        }
    }
}
