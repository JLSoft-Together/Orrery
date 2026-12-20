import AppKit

public struct FontSelection: Equatable, Sendable {
    public static let systemId = "system"
    public var ui = FontSelection.systemId
    public var code = FontSelection.systemId
    public var scale = 1.0

    public static let defaultUiId = "geist"
    public static let defaultCodeId = "geist-mono"

    public static func defaultId(_ kind: FontKind) -> String {
        let id = kind == .ui ? defaultUiId : defaultCodeId
        return Fonts.isValid(kind, id) ? id : systemId
    }

    public init(ui: String = FontSelection.systemId, code: String = FontSelection.systemId, scale: Double = 1) {
        self.ui = ui
        self.code = code
        self.scale = scale
    }
}

public struct FontChoice: Equatable, Sendable, Identifiable {
    public let id: String
    public let name: String
    public let kind: FontKind
    public let family: String
    public let bundled: Bool
}

public enum Fonts {
    private static let lock = NSLock()
    nonisolated(unsafe) private static var current = FontSelection()

    public static var selection: FontSelection {
        get { lock.lock(); defer { lock.unlock() }; return current }
        set { lock.lock(); current = newValue; lock.unlock() }
    }

    static let systemCode: [(id: String, name: String, family: String)] = [("menlo", "Menlo", "Menlo"), ("courier-new", "Courier New", "Courier New")]

    public static func choices(_ kind: FontKind) -> [FontChoice] {
        var out = [FontChoice(id: FontSelection.systemId, name: "System", kind: kind, family: "", bundled: false)]
        if kind == .code {
            out += systemCode.map { FontChoice(id: $0.id, name: $0.name, kind: .code, family: $0.family, bundled: false) }
        }
        out += FontRegistry.bundled.filter { $0.kind == kind }.map { FontChoice(id: $0.id, name: $0.name, kind: kind, family: $0.family, bundled: true) }
        return out
    }

    public static func isValid(_ kind: FontKind, _ id: String) -> Bool {
        choices(kind).contains { $0.id == id }
    }

    public static func ui(size: CGFloat, weight: NSFont.Weight = .regular) -> NSFont {
        let s = selection
        let scaled = size * CGFloat(s.scale)
        guard s.ui != FontSelection.systemId else { return .systemFont(ofSize: scaled, weight: weight) }
        return FontRegistry.uiFont(id: s.ui, size: scaled, weight: weight)
    }

    public static func code(size: CGFloat, weight: NSFont.Weight = .regular, scaled: Bool = true) -> NSFont {
        let s = selection
        let px = scaled ? size * CGFloat(s.scale) : size
        if let sys = systemCode.first(where: { $0.id == s.code }), FontRegistry.isInstalled(family: sys.family),
           let f = NSFont(name: sys.family, size: px) {
            return f
        }
        let id = FontRegistry.entry(s.code) != nil ? s.code : FontRegistry.defaultCodeId
        return FontRegistry.codeFont(size: px, weight: weight, id: id)
    }
}
