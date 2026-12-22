import SwiftUI
import OrreryBridge
import OrreryUI

public struct CheckStrip: View {
    private let opener: Bool
    let store: CheckStore
    let root: String

    public init(store: CheckStore, root: String, opener: Bool = false) {
        self.opener = opener
        self.store = store
        self.root = root
    }

    public var body: some View {
        VStack(alignment: .leading, spacing: Space.sm) {
            if store.picking == root {
                picker
            } else if let s = store.state(root) {
                result(s)
            } else if opener {
                HStack(spacing: Space.md) {
                    KitButton(L.s("files.check.open"), icon: .tasks, id: "run-check-open") { Task { await store.open(root) } }
                    Spacer(minLength: 0)
                }
            }
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    @ViewBuilder private var picker: some View {
        HStack(spacing: Space.md) {
            KitText(L.s("files.check.pick"), .caption, tone: .tertiary)
            Spacer(minLength: 0)
            IconButton(.close, label: L.s("files.check.close")) { store.closePicker() }
        }
        switch store.options {
        case .idle, .loading:
            ShimmerRows(count: 2)
        case .failed:
            HStack(spacing: Space.md) {
                InlineNote(L.s("files.check.loadFailed"), tone: .status(.error), icon: .error)
                KitButton(L.s("files.check.retry"), icon: .refresh) { Task { await store.open(root) } }
            }
        case .ready(let list):
            if list.isEmpty {
                KitText(L.s("files.check.empty"), .small, tone: .tertiary)
            } else {
                ScrollView(.vertical) {
                    VStack(alignment: .leading, spacing: Space.xs) {
                        ForEach(list) { p in
                            KitButton("\(p.name) (\(p.source))", icon: .run) { Task { await store.run(root, p) } }
                                .help(SecretMask.command(p.run))
                        }
                    }
                    .frame(maxWidth: .infinity, alignment: .leading)
                }
                .frame(maxHeight: Size.runLog)
            }
        }
    }

    @ViewBuilder private func result(_ s: CheckState) -> some View {
        let (icon, tone, text) = Self.look(s)
        HStack(alignment: .top, spacing: Space.md) {
            KitIcon(icon, tone: tone)
            KitText(text, .small, tone: tone, lines: 3)
                .frame(maxWidth: .infinity, alignment: .leading)
        }
        .accessibilityElement(children: .combine)
        if case .failed = s.phase, s.errors.isEmpty {
            KitText(L.s("files.check.noLocations"), .caption, tone: .tertiary, lines: 2)
        } else if s.truncated {
            KitText(L.s("files.check.truncated"), .caption, tone: .tertiary)
        }
        HStack(spacing: Space.md) {
            if s.phase == .running {
                KitButton(L.s("files.check.cancel"), icon: .stop, disabled: s.cancelling) { Task { await store.cancel(root) } }
            } else {
                KitButton(L.s("files.check.again"), icon: .refresh) { Task { await store.run(root, s.pick) } }
                KitButton(L.s("files.check.other")) { Task { await store.open(root) } }
                IconButton(.close, label: L.s("files.check.close")) { store.close(root) }
            }
            Spacer(minLength: 0)
        }
    }

    static func took(_ ms: Int) -> String {
        ms < 60_000 ? String(format: "%.1fs", Double(ms) / 1000) : "\(ms / 60_000)m \(ms / 1000 % 60)s"
    }

    static func look(_ s: CheckState) -> (Icon, Tone, String) {
        var args = ["name": s.pick.name, "errors": "\(s.errorCount)", "warnings": "\(s.warningCount)", "time": took(s.ms)]
        switch s.phase {
        case .running: return (.working, .status(.working), RunText.t(s.cancelling ? "files.check.cancelling" : "files.check.running", args))
        case .passed: return (.done, .status(.done), RunText.t("files.check.passed", args))
        case .failed(let code):
            args["code"] = code.map(String.init) ?? "?"
            return (.error, .status(.error), RunText.t("files.check.failed", args))
        case .timedOut: return (.waiting, .status(.waiting), RunText.t("files.check.timeout", args))
        case .cancelled: return (.stop, .secondary, RunText.t("files.check.cancelled", args))
        case .refused(let key): return (.error, .status(.error), RunText.t(key))
        }
    }
}

public struct CheckButton: View {
    let store: CheckStore
    let root: String

    public init(store: CheckStore, root: String) {
        self.store = store
        self.root = root
    }

    public var body: some View {
        IconButton(.tasks, label: L.s("files.check.open"), id: "run-check-open") {
            if store.picking == root { store.closePicker() } else { Task { await store.open(root) } }
        }
        .accessibilityAddTraits(store.picking == root ? .isSelected : [])
    }
}
