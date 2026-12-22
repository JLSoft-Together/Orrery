import SwiftUI
import OrreryBridge
import OrreryUI

struct RunTabs: View {
    @Bindable var model: RunModel
    let paste: (String) -> Void

    private var options: [(RunTab, String)] {
        [
            (.log, count("run.tab.log", model.logBuffer.count)),
            (.crash, count("run.tab.crash", model.crashes.count)),
            (.history, L.s("run.tab.history")),
        ]
    }

    private func count(_ key: String, _ n: Int) -> String {
        n > 0 ? L.f("run.tab.count", L.s(key), n) : L.s(key)
    }

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(spacing: Space.md) {
                Segmented(options, selection: $model.tab)
                Spacer(minLength: 0)
                KitButton(L.s("run.clear"), icon: .trash, disabled: model.logBuffer.isEmpty) { model.clearLog() }
            }
            Card(spacing: 0) {
                switch model.tab {
                case .log: logPanel
                case .crash: crashPanel
                case .history: historyPanel
                }
            }
        }
    }

    @ViewBuilder private var logPanel: some View {
        if model.logRows.isEmpty {
            EmptyState(.terminal, title: L.s("run.logEmptyTitle"), message: L.s("run.logEmptyBody")).frame(height: Size.runLog)
        } else {
            LogList(model.logRows).frame(height: Size.runLog)
        }
    }

    @ViewBuilder private var crashPanel: some View {
        if model.crashes.isEmpty {
            KitText(L.s("run.noCrash"), .small, tone: .tertiary).padding(Space.md)
        } else {
            VStack(spacing: Space.sm) {
                ForEach(model.crashes) { g in
                    Banner(.error, title: "\(g.exception) \(g.message)", tone: .status(.error), content: {
                        KitText(L.f("run.crashCount", g.count), .caption, tone: .tertiary)
                    }, actions: {
                        KitButton(L.s("run.fillAgent"), icon: .send) { paste(model.crashPrompt(g)) }
                    })
                }
            }
        }
    }

    @ViewBuilder private var historyPanel: some View {
        switch model.history {
        case .idle, .loading:
            ShimmerRows(count: 3)
        case .failed(let e):
            InlineNote(L.s(e.key), tone: .status(.error), icon: .error)
        case .ready(let items):
            if items.isEmpty {
                KitText(L.s("run.noHistory"), .small, tone: .tertiary).padding(Space.md)
            } else {
                VStack(spacing: 0) {
                    if let note = model.historyNote { InlineNote(note, tone: .status(.error), icon: .error) }
                    ForEach(RunModel.ordered(items)) { e in
                        HStack(spacing: Space.md) {
                            KitIcon(e.succeeded ? .done : .error, tone: .status(e.succeeded ? .done : .error))
                            KitText([e.config, e.device ?? ""].joined(separator: " "), .body, tone: .secondary)
                            Spacer(minLength: 0)
                            KitText(L.n("run.lines", Int(e.lines)), .caption, tone: .tertiary).frame(minWidth: Size.runCol, alignment: .trailing)
                            if e.pinned { Chip(L.s("run.hist.pin"), icon: .pin, tone: .secondary) }
                            IconButton(.pin, label: L.s(e.pinned ? "run.hist.unpin" : "run.hist.pinAct")) { Task { await model.pin(e) } }
                            IconButton(.trash, label: L.s("run.hist.delete")) { model.historyDelete = e }
                        }
                        .frame(height: Size.row)
                        .padding(.horizontal, Space.md)
                    }
                }
            }
        }
    }
}
