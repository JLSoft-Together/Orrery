import Foundation

public enum FontKind: String, Decodable, Sendable {
    case code
    case ui
}

public struct BundledFont: Decodable, Sendable, Equatable {
    public struct File: Decodable, Sendable, Equatable {
        public let file: String
        public let weight: [Int]
        public let postscript: String
    }

    public let id: String
    public let name: String
    public let kind: FontKind
    public let family: String
    public let variable: Bool
    public let vietnamese: Bool
    public let files: [File]

    public var weightRange: ClosedRange<Int> {
        let w = files.first?.weight ?? [400, 400]
        return w[0]...w[w.count - 1]
    }

    public func file(for weight: Int) -> File? {
        if variable { return files.first }
        return files.min { abs($0.weight[0] - weight) < abs($1.weight[0] - weight) }
    }

    public func clamp(_ weight: Int) -> Int {
        if variable { return min(max(weight, weightRange.lowerBound), weightRange.upperBound) }
        return file(for: weight)?.weight[0] ?? weight
    }
}

public enum FontCatalog {
    private struct Manifest: Decodable {
        let fonts: [BundledFont]
        let app: [BundledFont]?
    }

    public static func load(from directory: URL) -> [BundledFont] {
        guard let data = try? Data(contentsOf: directory.appendingPathComponent("manifest.json")),
              let m = try? JSONDecoder().decode(Manifest.self, from: data)
        else { return [] }
        return m.fonts + (m.app ?? [])
    }

    public static func directory(file: String = #filePath) -> URL? {
        let fm = FileManager.default
        var candidates: [URL] = []
        if let env = ProcessInfo.processInfo.environment["ORRERY_FONTS_DIR"] { candidates.append(URL(fileURLWithPath: env)) }
        if let res = Bundle.main.resourceURL { candidates.append(res.appendingPathComponent("Fonts")) }
        var up = URL(fileURLWithPath: file)
        for _ in 0..<8 {
            up.deleteLastPathComponent()
            candidates.append(up.appendingPathComponent("assets/fonts"))
        }
        return candidates.first { fm.fileExists(atPath: $0.appendingPathComponent("manifest.json").path) }
    }
}
