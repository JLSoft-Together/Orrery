import AppKit

@MainActor
public protocol KeyReserving: AnyObject {}

@MainActor
public protocol KeyCapturing: AnyObject {
    var capturesKeys: Bool { get }
}

@MainActor
public enum KeyFocus {
    public static let settingsSearchID = "settings-search"

    public static func fieldID(_ responder: NSResponder?) -> String? {
        let field = (responder as? NSTextView)?.delegate as? NSTextField ?? responder as? NSTextField
        guard let id = field?.identifier?.rawValue, !id.isEmpty else { return nil }
        return id
    }

    public static func capturing(_ responder: NSResponder?) -> Bool {
        if let c = responder as? any KeyCapturing { return c.capturesKeys }
        guard let v = responder as? CaptureView else { return false }
        return v.active
    }

    public static func editingText(_ responder: NSResponder?) -> Bool {
        if let tv = responder as? NSTextView { return tv.isEditable }
        return responder is NSTextField
    }

    public static func reserving(_ responder: NSResponder?) -> Bool {
        var r = responder
        while let cur = r {
            if cur is any KeyReserving { return true }
            r = cur.nextResponder
        }
        return false
    }
}
