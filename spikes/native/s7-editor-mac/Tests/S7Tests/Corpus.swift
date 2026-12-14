import Foundation
@testable import EditorKit

enum Corpus {
    static func repoRoot(from file: String = #filePath) -> URL? {
        var dir = URL(fileURLWithPath: file).deletingLastPathComponent()
        for _ in 0..<10 {
            if FileManager.default.fileExists(atPath: dir.appendingPathComponent("apps/web/src").path) { return dir }
            dir.deleteLastPathComponent()
        }
        return nil
    }

    static func tsText(lines target: Int, seed: Int = 0) -> (text: String, source: String) {
        guard let root = repoRoot(),
            let en = FileManager.default.enumerator(at: root.appendingPathComponent("apps/web/src"), includingPropertiesForKeys: nil)
        else { return (SampleCode.generate(lines: target), "synthetic") }
        var files: [URL] = []
        for case let u as URL in en where u.pathExtension == "ts" && !u.path.contains("node_modules") { files.append(u) }
        files.sort { $0.path < $1.path }
        if files.isEmpty { return (SampleCode.generate(lines: target), "synthetic") }
        var out = ""
        var count = 0
        var i = seed % files.count
        var loops = 0
        while count < target {
            if let t = try? String(contentsOf: files[i], encoding: .utf8) {
                out += t
                if !t.hasSuffix("\n") { out += "\n" }
                count += t.utf8.reduce(0) { $1 == 10 ? $0 + 1 : $0 } + 1
            }
            i = (i + 1) % files.count
            loops += 1
            if loops > files.count * 20 { break }
        }
        var lines = out.replacingOccurrences(of: "\r", with: "").components(separatedBy: "\n")
        if lines.count > target { lines = Array(lines.prefix(target)) }
        let text = lines.joined(separator: "\n") + "\n"
        return (text, "repo apps/web/src *.ts (\(files.count) files, loops \(loops))")
    }

    static func csvURL(from file: String = #filePath) -> URL {
        URL(fileURLWithPath: file).deletingLastPathComponent().deletingLastPathComponent().deletingLastPathComponent()
            .appendingPathComponent("s7-bench.csv")
    }
}

@MainActor
final class Csv {
    static let shared = Csv()
    private var rows: [String] = []
    var config: String {
        #if QA
        return "QA"
        #else
        return "Debug"
        #endif
    }

    func add(_ scenario: String, _ metric: String, _ value: Double, _ unit: String, note: String = "") {
        let row = "\(config),\(scenario),\(metric),\(String(format: "%.3f", value)),\(unit),\(note)"
        rows.append(row)
        print("S7BENCH \(row)")
        let url = Corpus.csvURL()
        let exists = FileManager.default.fileExists(atPath: url.path)
        var data = Data()
        if !exists { data.append(Data("config,scenario,metric,value,unit,note\n".utf8)) }
        data.append(Data((row + "\n").utf8))
        if let h = try? FileHandle(forWritingTo: url) {
            h.seekToEndOfFile()
            h.write(data)
            try? h.close()
        } else {
            try? data.write(to: url)
        }
    }
}

@inline(__always) func nowMs() -> Double { Double(clock_gettime_nsec_np(CLOCK_UPTIME_RAW)) / 1_000_000 }
