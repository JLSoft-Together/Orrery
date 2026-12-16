import AppKit
import E2EBridge
import OrreryBridge

extension StatusItemController {
    func e2eEntries() -> [(id: String, json: JSONValue, entry: TrayItem)] {
        model.view().items.enumerated().map { i, entry in
            switch entry {
            case .separator: return ("separator.\(i)", .obj(["kind": .string("separator")]), entry)
            case .header(let label): return ("header.\(i)", .obj(["id": .string("header.\(i)"), "label": .string(label), "kind": .string("header"), "enabled": .bool(false)]), entry)
            case .waiting(let id, let label): return (id, .obj(["id": .string(id), "label": .string(label), "kind": .string("entry"), "enabled": .bool(true)]), entry)
            case .action(let a, let label, let enabled): return ("\(a)", .obj(["id": .string("\(a)"), "label": .string(label), "kind": .string("entry"), "enabled": .bool(enabled)]), entry)
            case .check(let a, let label, let enabled, let checked): return ("\(a)", .obj(["id": .string("\(a)"), "label": .string(label), "kind": .string("check"), "enabled": .bool(enabled), "checked": .bool(checked)]), entry)
            }
        }
    }

    func e2eRead() -> JSONValue {
        let badge = NSApp.dockTile.badgeLabel.flatMap { Double($0) } ?? 0
        return .obj(["title": .string(item.button?.toolTip ?? item.button?.title ?? ""), "items": .array(e2eEntries().map(\.json)), "badge": .number(badge)])
    }

    func e2eClick(_ id: String) throws(E2EFailure) -> JSONValue {
        guard let hit = e2eEntries().first(where: { $0.id == id }) else { throw .notFound("no tray item \(id)") }
        let row = makeItem(hit.entry)
        guard let action = row.action else { throw E2EFailure(.disabled, "tray item \(id) has no action") }
        guard row.isEnabled else { throw E2EFailure(.disabled, "tray item \(id) is disabled") }
        NSApp.sendAction(action, to: row.target, from: row)
        return e2eRead()
    }
}
