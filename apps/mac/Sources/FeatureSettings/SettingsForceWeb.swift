import Foundation

public enum NativeRoutes {
    public static let all: [String] = [
        "view:inbox", "view:orbit", "view:usage", "view:history", "view:files", "view:changes",
        "view:disk", "view:devices", "view:run", "dialog:settings", "dialog:shortcuts", "dialog:update",
    ]

    public static var gateOpen: Bool {
        #if DEBUG
        true
        #else
        false
        #endif
    }

    public static func sanitize(_ raw: [String]) -> [String] {
        all.filter { raw.contains($0) }
    }

    public static func set(_ current: [String], route: String, on: Bool) -> [String] {
        var next = current.filter { $0 != route }
        if on, all.contains(route) { next.append(route) }
        return sanitize(next)
    }
}
