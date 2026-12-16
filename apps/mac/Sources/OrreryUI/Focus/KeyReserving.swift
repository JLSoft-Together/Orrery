import AppKit

@MainActor
public protocol KeyReserving: AnyObject {}

@MainActor
public enum KeyFocus {
    public static func capturing(_ responder: NSResponder?) -> Bool {
        guard let v = responder as? CaptureView else { return false }
        return v.active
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
