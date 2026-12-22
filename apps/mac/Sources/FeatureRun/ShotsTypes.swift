import Foundation
import OrreryBridge
import OrreryUI

public enum ShotVariant: String, Sendable, CaseIterable {
    case current, light, dark, font

    static let fontLarge = 1.3

    func applyArgs(_ serial: String) -> JSONValue? {
        var out: [String: JSONValue] = ["op": .string("apply"), "id": .string(serial)]
        switch self {
        case .current: return nil
        case .light: out["night"] = .bool(false)
        case .dark: out["night"] = .bool(true)
        case .font: out["fontScale"] = .number(Self.fontLarge)
        }
        return .object(out)
    }

    static func restoreArgs(_ serial: String) -> JSONValue {
        .object(["op": .string("restore"), "id": .string(serial)])
    }
}

public enum Shot: Sendable, Equatable {
    case done(URL)
    case failed(String)
}

public enum ShotBusy: Sendable, Equatable {
    case building
    case installing(String)
    case opening
    case capturing(String)
}

public enum ShotAsk: Sendable, Equatable {
    case capture([String])
    case build([String])
}

struct ShotBuilt: Sendable, Equatable {
    var apk = ""
    var package = ""
    var failure: String?

    static func outcome(_ payload: JSONValue) -> (session: String, built: ShotBuilt)? {
        guard payload["type"]?.string == "session", let session = payload["session"], let id = session["id"]?.string else { return nil }
        let failed: () -> ShotBuilt = {
            let code = session["failure"]?["code"]?.string ?? "cancelled"
            return ShotBuilt(failure: session["failure"]?["detail"]?.string.map { "\(code) \($0)" } ?? code)
        }
        switch session["state"]?.string {
        case "failed", "cancelled": return (id, failed())
        case "stopped":
            guard let path = session["apk"]?["path"]?.string, let package = session["apk"]?["applicationId"]?.string, !path.isEmpty, !package.isEmpty else { return (id, failed()) }
            return (id, ShotBuilt(apk: path, package: package))
        default: return nil
        }
    }
}

enum ShotErrors {
    static func changedNothing(_ v: JSONValue) -> Bool {
        switch v["error"]?.string {
        case "adb-missing", "not-connected", "read-failed", "save-failed", "denied", "invalid": true
        case "apply-failed": v["detail"]?.string == "restored"
        default: false
        }
    }

    static func ok(_ reply: Result<JSONValue, ChannelError>) -> Bool {
        if case .success(let v) = reply { return v["ok"]?.bool == true }
        return false
    }

    static func variant(_ reply: Result<JSONValue, ChannelError>) -> String {
        switch reply {
        case .failure(let e): return e.shown
        case .success(let v):
            let code = v["error"]?.string ?? ""
            switch code {
            case "read-failed", "save-failed", "apply-failed", "restore-failed", "corrupt": return L.s("run.shots.err.\(code)")
            case "adb-missing", "capture-failed", "denied", "invalid", "not-connected", "secure", "timeout", "unsupported": return DeviceToolText.message(code: code, detail: nil)
            default: return L.s("run.shots.err.unknown")
            }
        }
    }

    static func install(_ reply: Result<JSONValue, ChannelError>) -> String {
        switch reply {
        case .failure(let e): return e.shown
        case .success(let v):
            let code = v["error"]?.string ?? ""
            switch code {
            case "signature", "storage", "abi", "downgrade", "restricted": return L.s("run.shots.build.\(code)")
            case "adb-missing", "not-connected", "offline", "unauthorized", "denied", "invalid", "timeout", "launch-failed": return DeviceToolText.message(code: code, detail: nil)
            default: return L.s("run.shots.err.unknown")
            }
        }
    }
}
