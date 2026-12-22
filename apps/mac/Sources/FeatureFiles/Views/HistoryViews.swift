import SwiftUI
import OrreryBridge
import OrreryUI

struct FileHistoryPanel: View {
    let model: FilesModel
    let state: HistoryState
    let wrap: Bool

    var body: some View {
        VStack(spacing: 0) {
            HStack(spacing: Space.md) {
                KitText(L.s("files.m2.history.legend"), .small, tone: .tertiary)
                Spacer(minLength: Space.md)
                KitButton(L.s("files.m2.history.restore"), icon: .history, disabled: !state.restorable, id: "files-history-restore") { model.askRestore() }
                KitButton(L.s("files.m2.history.close"), variant: .ghost, disabled: state.restoring, id: "files-history-close") { model.closeHistory() }
            }
            .padding(.horizontal, Space.lg)
            .padding(.vertical, Space.xs)
            .hairline(.bottom)
            if let note = state.note {
                let done = note == "files.m2.history.restore.done"
                InlineNote(L.s(note), tone: done ? .secondary : .status(.error), icon: done ? .done : .error)
                    .padding(.horizontal, Space.lg)
                    .padding(.vertical, Space.xs)
            }
            content.frame(maxWidth: .infinity, maxHeight: .infinity)
        }
    }

    @ViewBuilder private var content: some View {
        if state.loading && state.versions.isEmpty {
            ShimmerRows().padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
        } else if let error = state.error {
            EmptyState(.error, title: L.s(error), message: state.path) {
                KitButton(L.s("files.m2.history.retry"), icon: .refresh) { Task { await model.loadHistory() } }
            }
        } else if state.versions.isEmpty {
            EmptyState(.history, title: L.s("files.m2.history.empty.title"), message: L.s("files.m2.history.empty.body"))
        } else {
            HStack(spacing: 0) {
                ScrollView {
                    VStack(alignment: .leading, spacing: Space.xxs) {
                        ForEach(state.versions) { v in
                            ListRow(DraftText.stamp(v.time), selected: state.picked == v.id, style: .files, onTap: { Task { await model.pickVersion(v.id) } }) {
                                KitIcon(.history, size: .md, tone: .tertiary)
                            } trailing: {
                                KitText(FilesView.bytes(Int64(v.size)), .caption, tone: .tertiary)
                            }
                        }
                    }
                    .padding(Space.sm)
                }
                .frame(width: Size.orbitCard)
                .hairline(.trailing)
                compare.frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .topLeading)
            }
        }
    }

    @ViewBuilder private var compare: some View {
        switch state.compare {
        case .none:
            EmptyView()
        case .loading:
            ShimmerRows(count: 8).padding(Space.xl)
        case .same:
            KitText(L.s("files.m2.history.same"), .small, tone: .secondary).padding(Space.lg)
        case .failed:
            KitText(L.s("files.m2.history.err.failed"), .small, tone: .status(.error)).padding(Space.lg)
        case .ready(let diff):
            CodeView(DraftCompareView.lines(diff), style: CodeLineStyle(wrap: wrap, twoGutters: true), minimap: false)
                .kitSurface(.sunken)
        }
    }
}

struct RestoreConfirm: View {
    let model: FilesModel

    var body: some View {
        if let state = model.history, state.confirm, let version = state.pickedVersion {
            ConfirmCard(
                .history, title: L.s("files.m2.history.restore.title"),
                message: L.f("files.m2.history.restore.ask", DraftText.stamp(version.time)),
                preview: [state.path], confirmTitle: L.s("files.m2.history.restore"),
                confirm: { Task { await model.confirmRestore() } }, cancel: { model.cancelRestore() }
            )
        }
    }
}
