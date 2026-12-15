import Foundation
@preconcurrency import OrreryFFI

public enum CoreToastKind: String, Sendable, CaseIterable {
    case info, warning, undo, `break`, phoneFail
}

public struct CoreToastAction: Sendable, Equatable, Identifiable {
    public let id: String
    public let label: String
    public let primary: Bool

    public init(id: String, label: String, primary: Bool = false) {
        self.id = id
        self.label = label
        self.primary = primary
    }
}

public struct CoreToast: Sendable, Equatable, Identifiable {
    public let id: String
    public let kind: CoreToastKind
    public let title: String?
    public let text: String
    public let detail: String?
    public let actions: [CoreToastAction]

    public init(id: String, kind: CoreToastKind, title: String? = nil, text: String, detail: String? = nil, actions: [CoreToastAction] = []) {
        self.id = id
        self.kind = kind
        self.title = title
        self.text = text
        self.detail = detail
        self.actions = actions
    }
}

public enum CoreToasts {
    public static let event = "ccm:toasts"

    public static func parse(_ json: String) -> [CoreToast] {
        guard case .array(let list)? = IpcReply.parse(json)["toasts"] else { return [] }
        return list.compactMap(row)
    }

    static func row(_ v: JSONValue) -> CoreToast? {
        guard let id = v["id"]?.string, let input = v["input"],
              let kind = input["kind"]?.string.flatMap(CoreToastKind.init(rawValue:)),
              let text = input["text"]?.string else { return nil }
        var actions: [CoreToastAction] = []
        if case .array(let list)? = input["actions"] {
            for a in list {
                guard let aid = a["id"]?.string, let label = a["label"]?.string else { continue }
                var primary = false
                if case .bool(let b)? = a["primary"] { primary = b }
                actions.append(CoreToastAction(id: aid, label: label, primary: primary))
            }
        }
        return CoreToast(id: id, kind: kind, title: input["title"]?.string.flatMap(nonEmpty), text: text, detail: input["detail"]?.string.flatMap(nonEmpty), actions: actions)
    }

    private static func nonEmpty(_ s: String) -> String? { s.isEmpty ? nil : s }
}

public protocol ToastPort: Sendable {
    func dismiss(_ id: String)
    func hold(_ id: String, _ on: Bool)
    func act(_ id: String, _ action: String)
}

public final class FfiToastPort: ToastPort, Sendable {
    private enum Op: Sendable {
        case dismiss(String)
        case hold(String, Bool)
        case act(String, String)
    }

    private let ops: AsyncStream<Op>.Continuation

    public init(slot: CoreSlot) {
        let (stream, continuation) = AsyncStream<Op>.makeStream()
        ops = continuation
        Task.detached(priority: .userInitiated) {
            for await op in stream {
                guard let host = await slot.wait() else { continue }
                switch op {
                case .dismiss(let id): host.handle.toastDismiss(id: id)
                case .hold(let id, let on): host.handle.toastHold(id: id, on: on)
                case .act(let id, let action): host.handle.toastAct(id: id, action: action)
                }
            }
        }
    }

    deinit {
        ops.finish()
    }

    public func dismiss(_ id: String) { ops.yield(.dismiss(id)) }
    public func hold(_ id: String, _ on: Bool) { ops.yield(.hold(id, on)) }
    public func act(_ id: String, _ action: String) { ops.yield(.act(id, action)) }
}
