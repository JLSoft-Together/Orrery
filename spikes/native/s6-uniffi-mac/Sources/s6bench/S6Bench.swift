import Foundation
import S6Kit

@main
enum S6Bench {
    @MainActor
    static func main() async {
        let args = Array(CommandLine.arguments.dropFirst())
        let cmd = args.first ?? "help"
        func value(_ name: String) -> String? {
            guard let i = args.firstIndex(of: name), i + 1 < args.count else { return nil }
            return args[i + 1]
        }
        do {
            switch cmd {
            case "push":
                var spec = ScenarioSpec(
                    label: value("--label") ?? "push",
                    eventsPerSec: UInt32(value("--rate") ?? "200") ?? 200,
                    seconds: Double(value("--seconds") ?? "30") ?? 30
                )
                spec.hidden = args.contains("--hidden")
                spec.heartbeat = !args.contains("--no-heartbeat")
                spec.measureBytes = args.contains("--bytes")
                let r = try await Bench.runPush(spec)
                print(r.summary)
                if let path = value("--csv") { try append(path, Bench.csvRows(r)) }
            case "lift":
                let rows = UInt32(value("--rows") ?? "100") ?? 100
                let iters = Int(value("--iters") ?? "2000") ?? 2000
                print(Micro.liftApply(rows: rows, iters: iters).summary)
            case "cancel":
                print(await Micro.cancelPlain().summary)
                print(await Micro.cancelToken().summary)
            default:
                print("usage: s6bench push|lift|cancel [--label L] [--rate N] [--seconds S] [--hidden] [--bytes] [--csv PATH]")
            }
        } catch {
            print("[s6] error \(error)")
            exit(1)
        }
    }

    static func append(_ path: String, _ text: String) throws {
        let url = URL(fileURLWithPath: path)
        if !FileManager.default.fileExists(atPath: path) {
            try Bench.csvHeader().write(to: url, atomically: true, encoding: .utf8)
        }
        let h = try FileHandle(forWritingTo: url)
        defer { try? h.close() }
        try h.seekToEnd()
        try h.write(contentsOf: Data(text.utf8))
    }
}
