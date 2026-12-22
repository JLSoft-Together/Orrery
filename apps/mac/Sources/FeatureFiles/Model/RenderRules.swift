import Foundation
import OrreryBridge

public enum RenderKind: String, Sendable, Equatable {
    case layout, drawable
}

public struct PreviewDevice: Sendable, Equatable, Identifiable {
    public var id: String
    public var width: Int
    public var height: Int
    public var density: Int

    public static let all = [
        PreviewDevice(id: "phone", width: 1080, height: 2400, density: 420),
        PreviewDevice(id: "compact", width: 720, height: 1600, density: 320),
        PreviewDevice(id: "tablet", width: 1600, height: 2560, density: 320),
        PreviewDevice(id: "foldable", width: 1840, height: 2208, density: 420),
    ]

    public static let locales = ["", "en", "vi", "fr", "de", "es", "ja", "ko", "ar"]
}

public struct RenderOptions: Sendable, Equatable {
    public var device = PreviewDevice.all[0]
    public var night = false
    public var locale = ""

    public init() {}
}

public struct RenderNote: Sendable, Equatable, Identifiable {
    public var id: Int
    public var severity: String
    public var message: String
}

public struct RenderSwatch: Sendable, Equatable, Identifiable {
    public var id: Int
    public var state: String
    public var color: String

    public var rgba: (r: Double, g: Double, b: Double, a: Double)? {
        var hex = color.hasPrefix("#") ? String(color.dropFirst()) : color
        if hex.count == 6 { hex = "ff" + hex }
        guard hex.count == 8, let v = UInt32(hex, radix: 16) else { return nil }
        let part = { (shift: UInt32) in Double((v >> shift) & 0xff) / 255 }
        return (part(16), part(8), part(0), part(24))
    }
}

public struct RenderResult: Sendable, Equatable {
    public var width = 0
    public var height = 0
    public var millis = 0
    public var url: String?
    public var flags: [String] = []
    public var notes: [RenderNote] = []
    public var swatches: [RenderSwatch] = []

    public init() {}

    static func parse(_ v: JSONValue) -> RenderResult {
        var r = RenderResult()
        r.width = v["width"]?.int ?? 0
        r.height = v["height"]?.int ?? 0
        r.millis = v["renderMs"]?.int ?? 0
        r.url = v["pngUrl"]?.string
        r.flags = ["frameworkOnly", "builtinLibs", "sourceOnly"].filter { v[$0]?.bool == true }
        r.notes = (v["diagnostics"]?.array ?? []).prefix(30).enumerated().map { i, d in
            RenderNote(id: i, severity: d["severity"]?.string ?? "info", message: d["message"]?.string ?? "")
        }
        r.swatches = (v["swatches"]?.array ?? []).prefix(16).enumerated().map { i, s in
            RenderSwatch(id: i, state: s["state"]?.string ?? "", color: s["color"]?.string ?? "")
        }
        return r
    }
}

public struct RendererInfo: Sendable, Equatable {
    public var available = false
    public var installed = false
    public var sizeBytes: Int64 = 0
    public var downloadBytes: Int64 = 0
    public var bundle = "missing"
    public var percent = 0
    public var code: String?
    public var javaProblem: String?

    public init() {}

    static func parse(install: JSONValue, status: JSONValue) -> RendererInfo {
        var out = RendererInfo()
        out.installed = install["installed"]?.bool == true
        out.available = install["available"]?.bool == true || status["jar"]?.bool == true
        out.sizeBytes = Int64(install["sizeBytes"]?.number ?? 0)
        out.downloadBytes = Int64(install["downloadBytes"]?.number ?? 0)
        out.bundle = status["bundle"]?["state"]?.string ?? install["bundle"]?["state"]?.string ?? "missing"
        out.percent = status["bundle"]?["pct"]?.int ?? 0
        out.code = status["bundle"]?["code"]?.string
        if status["jdk"]?["ok"]?.bool != true { out.javaProblem = status["jdk"]?["code"]?.string ?? "jdk-missing" }
        return out
    }
}

public enum RenderRules {
    public static let maxSourceBytes = 1 << 20
    public static let scale = 0.5
    static let imageExtensions: Set<String> = ["png", "jpg", "jpeg", "webp", "gif", "bmp", "heic"]

    public static func kind(_ path: String) -> RenderKind? {
        let parts = path.split(separator: "/").map { $0.lowercased() }
        let n = parts.count
        guard n >= 3, parts[n - 1].hasSuffix(".xml"), parts[n - 3] == "res" else { return nil }
        let folder = parts[n - 2].split(separator: "-").first.map(String.init) ?? ""
        switch folder {
        case "layout": return .layout
        case "drawable", "mipmap", "color": return .drawable
        default: return nil
        }
    }

    public static func isImage(_ path: String) -> Bool {
        imageExtensions.contains((path as NSString).pathExtension.lowercased())
    }

    public static func inside(_ path: String, root: String) -> Bool {
        guard !root.isEmpty, path.hasPrefix("/") else { return false }
        let real = { (p: String) in URL(fileURLWithPath: p).resolvingSymlinksInPath().standardizedFileURL.path }
        let base = real(root)
        return real(path).hasPrefix(base.hasSuffix("/") ? base : base + "/")
    }

    public static func args(_ kind: RenderKind, file: String, text: String, options: RenderOptions) -> [JSONValue] {
        let d = options.device
        var request: [String: JSONValue] = ["file": .string(file), "text": .string(text), "night": .bool(options.night)]
        switch kind {
        case .drawable:
            request["width"] = .number(Double(d.width))
            request["height"] = .number(Double(d.height))
            request["density"] = .number(Double(d.density))
        case .layout:
            request["device"] = .object(["width": .number(Double(d.width)), "height": .number(Double(d.height)), "density": .number(Double(d.density))])
            request["scale"] = .number(scale)
            if !options.locale.isEmpty { request["locale"] = .string(options.locale) }
        }
        return [.object(request)]
    }

    public static func errorKey(_ code: String) -> String {
        switch code {
        case "timeout": "m15.err.timeout"
        case "crashed": "m15.err.crashed"
        case "too-large": "m15.err.tooLarge"
        case "missing": "m15.err.missing"
        case "not-drawable": "m15.err.notDrawable"
        case "image": "m15.err.image"
        case "bad-params": "m15.err.badParams"
        default: "m15.err.other"
        }
    }

    public static func installErrorKey(_ code: String) -> String {
        if code.contains("network") || code.contains("http-") || code.contains("redirect") || code.contains("host-not") { return "m15.install.err.network" }
        if code.contains("sha256") || code.contains("size-mismatch") || code.contains("incomplete") || code.contains("zip") { return "m15.install.err.integrity" }
        if code == "unsupported-os" { return "m15.install.err.os" }
        return "m15.install.err.other"
    }

    public static func javaKey(_ code: String) -> String {
        code == "jdk-old" ? "m15.java.old" : "m15.java.missing"
    }
}
