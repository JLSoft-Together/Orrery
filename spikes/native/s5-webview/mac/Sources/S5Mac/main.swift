import AppKit
import Foundation
import S5Core

MainActor.assumeIsolated {
    var o = Options()
    var args = Array(CommandLine.arguments.dropFirst())
    while !args.isEmpty {
        let a = args.removeFirst()
        switch a {
        case "--only": o.only = Set(args.removeFirst().split(separator: ",").map(String.init))
        case "--out": o.out = args.removeFirst()
        case "--hide-seconds": o.hideSeconds = Double(args.removeFirst()) ?? 300
        case "--profile-src": o.profileSrc = args.removeFirst()
        case "--profile-uuid": o.profileUUID = args.removeFirst()
        default: break
        }
    }
    setvbuf(stdout, nil, _IOLBF, 0)
    Proc.captureBaseline()
    let app = NSApplication.shared
    app.setActivationPolicy(.regular)
    let h = Harness()
    let opts = o
    Task { @MainActor in
        let all: [(String, () async -> Void)] = [
            ("1", { await h.s51() }), ("2", { await h.s52() }), ("3", { await h.s53() }), ("4", { await h.s54() }),
            ("6", { await h.s56() }), ("7", { await h.s57() }), ("8", { await h.s58() }), ("9", { await h.s59() }),
            ("10", { await h.s510(opts) }), ("11", { await h.s511() }), ("12", { await h.s512(opts) }),
            ("13", { await h.s513() }), ("14", { await h.s514() }),
        ]
        for (k, run) in all where opts.only.isEmpty || opts.only.contains(k) {
            print("== S5.\(k) start")
            await run()
        }
        try? FileManager.default.createDirectory(atPath: opts.out, withIntermediateDirectories: true)
        var m = CsvTable(header: ["scenario", "metric", "value", "unit"])
        for x in h.metrics { m.add([x.scenario, x.name, x.value, x.unit]) }
        try? m.render().write(toFile: opts.out + "/s5-mac.csv", atomically: true, encoding: .utf8)
        var v = CsvTable(header: ["scenario", "status", "note"])
        for x in h.verdicts { v.add([x.scenario, x.status, x.note]) }
        try? v.render().write(toFile: opts.out + "/s5-mac-verdict.csv", atomically: true, encoding: .utf8)
        print("== done")
        exit(0)
    }
    app.run()
}
