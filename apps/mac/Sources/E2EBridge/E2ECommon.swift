import AppKit
import Foundation
import OrreryBridge
@preconcurrency import OrreryFFI

public struct E2EHostHooks: Sendable {
    public var vm: (@MainActor @Sendable (String) throws(E2EFailure) -> JSONValue)?
    public var statusRead: (@MainActor @Sendable () throws(E2EFailure) -> JSONValue)?
    public var statusClick: (@MainActor @Sendable (String) throws(E2EFailure) -> JSONValue)?
    public var prefsGet: (@MainActor @Sendable (String) throws(E2EFailure) -> JSONValue)?
    public var prefsSet: (@MainActor @Sendable (String, JSONValue) throws(E2EFailure) -> JSONValue)?
    public var seed: (@MainActor @Sendable (String, JSONValue) async throws(E2EFailure) -> JSONValue)?
    public var toastReply: (@MainActor @Sendable (String, String, String?) async throws(E2EFailure) -> JSONValue)?
    public var openLink: (@MainActor @Sendable (String) throws(E2EFailure) -> JSONValue)?
    public var terminalText: (@MainActor @Sendable (String) throws(E2EFailure) -> [String])?
    public var coreHandle: (@Sendable () -> CoreHandle?)?
    public var agentFocus: (@MainActor @Sendable () -> Bool)?
    public var mainMenu: (@MainActor @Sendable () -> NSMenu?)?

    public init() {}
}

public enum E2EMenu {
    static func norm(_ s: String) -> String {
        s.replacingOccurrences(of: "…", with: "").replacingOccurrences(of: "...", with: "").trimmingCharacters(in: .whitespaces).lowercased()
    }

    @MainActor
    public static func resolve(_ path: [String], in root: NSMenu) throws(E2EFailure) -> (menu: NSMenu, index: Int) {
        guard !path.isEmpty else { throw .badArgs("menu path is empty") }
        var menu = root
        for (i, step) in path.enumerated() {
            menu.update()
            let want = norm(step)
            guard let idx = menu.items.firstIndex(where: { !$0.isSeparatorItem && (norm($0.title) == want || $0.identifier?.rawValue == step) }) else {
                throw .notFound("no menu item \(step)")
            }
            if i == path.count - 1 { return (menu, idx) }
            guard let sub = menu.items[idx].submenu else { throw .badArgs("\(step) has no submenu") }
            menu = sub
        }
        throw .notFound("no menu item")
    }

    @MainActor
    public static func perform(_ path: [String], in root: NSMenu) throws(E2EFailure) {
        let (menu, idx) = try resolve(path, in: root)
        let item = menu.items[idx]
        if !item.isEnabled { throw E2EFailure(.disabled, "\(item.title) is disabled") }
        if item.hasSubmenu { throw .badArgs("\(item.title) is a submenu") }
        menu.performActionForItem(at: idx)
    }
}

public enum E2ECommon {
    public static func notifyLog(since: UInt64?, log: NoticeLog = .shared) -> JSONValue {
        .array(log.since(since ?? 0).map { e in
            var row: [String: JSONValue] = ["seq": .number(Double(e.seq)), "kind": .string(e.kind), "title": .string(e.title), "body": .string(e.body), "masked": .bool(true), "reply": .bool(e.reply)]
            if let id = e.id { row["id"] = .string(id) }
            return .object(row)
        })
    }

    public static func answer(dialog: String, value: JSONValue, answers: DialogAnswers = .shared) throws(E2EFailure) -> JSONValue {
        guard !dialog.isEmpty else { throw .badArgs("dialog is empty") }
        answers.push(dialog: dialog, value: value)
        return .obj(["pending": .number(Double(answers.pending))])
    }
}
