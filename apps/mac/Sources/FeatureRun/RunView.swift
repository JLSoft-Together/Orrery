import SwiftUI
import OrreryBridge
import OrreryUI

public struct RunActions {
    public var paste: (String) -> Void
    public var openFile: (String, Int) -> Void
    public var canPaste: @MainActor () -> Bool

    public init(paste: @escaping (String) -> Void = { _ in }, openFile: @escaping (String, Int) -> Void = { _, _ in }, canPaste: @escaping @MainActor () -> Bool = { true }) {
        self.canPaste = canPaste
        self.openFile = openFile
        self.paste = paste
    }
}

public struct RunView: View {
    @Bindable var model: RunModel
    let actions: RunActions

    public init(model: RunModel, actions: RunActions = RunActions()) {
        self.model = model
        self.actions = actions
    }

    public var body: some View {
        VStack(spacing: 0) {
            PageHeader(.run, title: L.s("run.title")) {
                Spacer(minLength: Space.md)
                IconButton(.refresh, label: L.s("run.redetect")) { Task { await model.refresh() } }
                    .disabled(model.cwd == nil)
            }
            content
        }
        .elevation(.raised, surface: .surface)
        .overlay { RunSheetHost(model: model, actions: actions) }
        .overlay {
            if let e = model.historyDelete {
                ConfirmCard(
                    .trash, title: L.s("run.hist.deleteTitle"), message: RunText.t("run.hist.deleteBody", ["name": e.config]),
                    confirmTitle: L.s("run.hist.delete"), confirm: { Task { await model.deleteHistory() } }, cancel: { model.historyDelete = nil }
                )
            }
        }
        .task { model.listen() }
    }

    @ViewBuilder private var content: some View {
        if model.cwd == nil {
            EmptyState(.folder, title: L.s("run.noRootTitle"), message: L.s("run.noRoot"))
        } else if let e = model.unavailable {
            EmptyState(.run, title: L.s("run.off.title"), message: L.s(e.key) + (e.detail.isEmpty ? "" : " " + e.detail))
        } else {
            ScrollView(.vertical) {
                VStack(alignment: .leading, spacing: Space.xl) {
                    RunHeader(model: model)
                    RunPickers(model: model)
                    RunBar(model: model)
                    RunToolbar(model: model)
                    if let root = model.cwd { CheckStrip(store: model.checks, root: root, opener: true) }
                    if let root = model.cwd, !model.problemItems.isEmpty {
                        ProblemBar(items: model.problemItems, root: root, open: actions.openFile) { model.clearProblems() }
                    }
                    if let root = model.cwd, !model.logRefs.isEmpty {
                        LogRefBar(refs: model.logRefs, root: root, open: actions.openFile)
                    }
                    RunTabs(model: model, paste: actions.paste)
                    KitText(L.s(model.liveId == nil ? "run.hint" : "run.liveHint"), .caption, tone: .tertiary, lines: 2)
                }
                .padding(Space.xxl)
            }
        }
    }
}

struct RunHeader: View {
    let model: RunModel

    var body: some View {
        HStack(spacing: Space.md) {
            KitIcon(.folder, tone: .secondary)
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(model.cwd ?? "", .body, truncation: .middle)
                if model.detect.isLoading {
                    Shimmer(width: Size.runPicker)
                } else if let d = model.detect.value ?? nil {
                    KitText(d.summary, .caption, tone: .tertiary)
                }
            }
            Spacer(minLength: 0)
        }
    }
}

struct RunPickers: View {
    @Bindable var model: RunModel

    var body: some View {
        HStack(alignment: .top, spacing: Space.x4) {
            picker(title: L.s("run.configs"), load: model.configs.map { $0.map { ($0.id, $0.name) } }, empty: L.s("run.noConfigs"), selection: $model.configId)
            picker(title: L.s("run.device"), load: model.devices.map { $0.map { ($0.id, $0.name) } }, empty: L.s("run.noDevices"), selection: $model.deviceId)
        }
    }

    @ViewBuilder private func picker(title: String, load: Load<[(String, String)]>, empty: String, selection: Binding<String?>) -> some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            SectionLabel(title)
            switch load {
            case .idle, .loading:
                ShimmerRows(count: 1)
            case .failed(let e):
                InlineNote(L.s(e.key), tone: .status(.error), icon: .error)
            case .ready(let items):
                if items.isEmpty {
                    KitText(empty, .small, tone: .tertiary)
                } else {
                    Segmented(items, selection: Binding(get: { selection.wrappedValue ?? "" }, set: { selection.wrappedValue = $0 }))
                }
            }
        }
    }
}

extension Load {
    func map<U: Sendable>(_ f: (T) -> U) -> Load<U> {
        switch self {
        case .idle: .idle
        case .loading: .loading
        case .ready(let v): .ready(f(v))
        case .failed(let e): .failed(e)
        }
    }
}

struct RunBar: View {
    let model: RunModel

    var body: some View {
        VStack(alignment: .leading, spacing: Space.md) {
            HStack(spacing: Space.md) {
                KitButton(L.s("run.start"), icon: .run, variant: .primary, disabled: !model.canRun) { Task { await model.run() } }
                KitButton(L.s("run.stop"), icon: .stop, disabled: !model.canStop) { Task { await model.stopRun() } }
                if model.isFlutterSession {
                    KitButton(L.s("run.hotReload"), icon: .hotReload, disabled: !model.canReload) { Task { await model.reload(full: false) } }
                    KitButton(L.s("run.restart"), icon: .refresh, disabled: !model.canReload) { Task { await model.reload(full: true) } }
                }
                Spacer(minLength: 0)
                RunPhaseChip(phase: model.phase)
            }
            if let p = model.progress { ProgressBar(fraction: p, tone: .status(.working)) }
            if let e = model.errorMessage { Banner(.error, title: e, tone: .status(.error), actions: { EmptyView() }) }
        }
    }
}

struct RunPhaseChip: View {
    let phase: RunPhase

    var body: some View {
        let (icon, tone): (Icon, Tone) = switch phase {
        case .idle: (.idle, .tertiary)
        case .building, .installing: (.working, .status(.working))
        case .running: (.done, .status(.done))
        case .stopped: (.stop, .secondary)
        case .failed: (.error, .status(.error))
        }
        Chip(L.s("run.phase.\(phase.rawValue)"), icon: icon, tone: tone)
    }
}
