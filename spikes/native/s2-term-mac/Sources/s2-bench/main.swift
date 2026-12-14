import Foundation
import COrrery
import S2FFI
import S2Core
import SwiftTerm

setvbuf(stdout, nil, _IOLBF, 0)
let mode = CommandLine.arguments.dropFirst().first ?? "all"
let chunkLen = 65536
let iters = 10000

final class Counter: @unchecked Sendable {
    var calls = 0
    var bytes = 0
    var perCall = Samples()
    var last: UInt64 = 0
    var done = false
}

final class UdSink: ByteSink, @unchecked Sendable {
    let c = Counter()
    func onBytes(pane: UInt64, data: Data) {
        c.calls += 1
        c.bytes += data.count
    }
}

func benchFfi() {
    print("## ffi 10000 x 64KiB")
    let total = Double(iters * chunkLen) / 1048576.0

    let cc = Counter()
    let ctx = Unmanaged.passRetained(cc).toOpaque()
    orrery_term_set_byte_cb(ctx) { ctx, _, ptr, len in
        let c = Unmanaged<Counter>.fromOpaque(ctx!).takeUnretainedValue()
        let a = [UInt8](UnsafeBufferPointer(start: ptr, count: len))
        c.calls += 1
        c.bytes += Int(a[0]) &+ Int(a[len - 1]) &+ a.count
    }
    var t0 = nowNs()
    orrery_bench_c_push(1, UInt64(iters), chunkLen)
    var dt = Double(nowNs() - t0) / 1e6
    print(String(format: "c_abi_cb_copy      total=%.1f ms per_call=%.4f ms thr=%.0f MiB/s calls=%d", dt, dt / Double(iters), total / (dt / 1000), cc.calls))

    orrery_term_set_byte_cb(ctx) { ctx, _, ptr, len in
        let c = Unmanaged<Counter>.fromOpaque(ctx!).takeUnretainedValue()
        c.calls += 1
        c.bytes += Int(ptr?.pointee ?? 0) &+ len
    }
    t0 = nowNs()
    orrery_bench_c_push(1, UInt64(iters), chunkLen)
    dt = Double(nowNs() - t0) / 1e6
    print(String(format: "c_abi_cb_nocopy    total=%.1f ms per_call=%.4f ms thr=%.0f MiB/s", dt, dt / Double(iters), total / (dt / 1000)))
    orrery_term_clear_byte_cb()

    let sink = UdSink()
    t0 = nowNs()
    benchPush(sink: sink, pane: 1, n: UInt64(iters), len: UInt64(chunkLen))
    dt = Double(nowNs() - t0) / 1e6
    print(String(format: "uniffi_callback_vec total=%.1f ms per_call=%.4f ms thr=%.0f MiB/s (Rust clone included) calls=%d", dt, dt / Double(iters), total / (dt / 1000), sink.c.calls))

    var s = Samples()
    t0 = nowNs()
    var sum = 0
    for _ in 0..<iters {
        let a = nowNs()
        let v = benchChunk(len: UInt64(chunkLen))
        s.add(Double(nowNs() - a) / 1e6)
        sum += v.count
    }
    dt = Double(nowNs() - t0) / 1e6
    print(String(format: "uniffi_return_vec  total=%.1f ms per_call=%.4f ms thr=%.0f MiB/s (Rust gen+copy)", dt, dt / Double(iters), total / (dt / 1000)), s.line("ms"))

    let payload = Data(repeating: 65, count: chunkLen)
    t0 = nowNs()
    for _ in 0..<iters { sum += Int(benchWrite(data: payload)) }
    dt = Double(nowNs() - t0) / 1e6
    print(String(format: "uniffi_swift_to_rust total=%.1f ms per_call=%.4f ms thr=%.0f MiB/s", dt, dt / Double(iters), total / (dt / 1000)))

    let t1 = nowNs()
    var g = 0
    var seed = [UInt8](repeating: 1, count: chunkLen)
    for _ in 0..<iters { seed[0] &+= 1; let c = seed.withUnsafeBufferPointer { [UInt8]($0) }; g += Int(c[0]) &+ Int(c[chunkLen - 1]) }
    dt = Double(nowNs() - t1) / 1e6
    print(String(format: "baseline_swift_array_copy total=%.1f ms per_call=%.4f ms (g=%d sum=%d)", dt, dt / Double(iters), g, sum))
}

func makeChunk(_ len: Int) -> [UInt8] { [UInt8](benchChunk(len: UInt64(len))) }

func benchFeed() {
    print("## feed throughput headless SwiftTerm (scrollback 3000, 160x50)")
    let chunk = makeChunk(chunkLen)
    for (label, total) in [("10MiB", 10), ("100MiB", 100)] {
        let d = CountingDelegate()
        let t = Terminal(delegate: d, options: TerminalOptions(cols: 160, rows: 50, scrollback: 3000))
        let n = total * 1048576 / chunkLen
        let cpu0 = cpuSeconds()
        let t0 = nowNs()
        for _ in 0..<n { t.feed(buffer: chunk[...]) }
        let dt = Double(nowNs() - t0) / 1e9
        let cpu = cpuSeconds() - cpu0
        let st = screenText(t)
        print("  check: yDisp=\(t.buffer.yDisp) row0=\(st[0].prefix(30).debugDescription) row49=\(st[49].prefix(30).debugDescription)")
        print(String(format: "feed %@ time=%.2f s thr=%.1f MiB/s cpu=%.2f s rss=%.1f MiB", label, dt, Double(total) / dt, cpu, residentMiB()))
    }
    print("## feed chunk size effect (10 MiB)")
    for cl in [4096, 16384, 65536, 262144, 524288] {
        let d = CountingDelegate()
        let t = Terminal(delegate: d, options: TerminalOptions(cols: 160, rows: 50, scrollback: 3000))
        let c = makeChunk(cl)
        let n = 10 * 1048576 / cl
        let t0 = nowNs()
        var worst = 0.0
        for _ in 0..<n {
            let a = nowNs()
            t.feed(buffer: c[...])
            worst = max(worst, Double(nowNs() - a) / 1e6)
        }
        let dt = Double(nowNs() - t0) / 1e9
        print(String(format: "chunk=%6d thr=%.1f MiB/s worst_feed=%.2f ms", cl, 10 / dt, worst))
    }
    print("## RAM per pane model, scrollback full")
    let base = physFootprintMiB()
    var keep: [Terminal] = []
    for _ in 0..<6 {
        let d = CountingDelegate()
        let t = Terminal(delegate: d, options: TerminalOptions(cols: 160, rows: 50, scrollback: 3000))
        for _ in 0..<64 { t.feed(buffer: chunk[...]) }
        keep.append(t)
    }
    print(String(format: "6 headless models full scrollback: footprint delta=%.1f MiB => %.1f MiB/pane", physFootprintMiB() - base, (physFootprintMiB() - base) / 6))
    _ = keep.count
}

func benchDsr() {
    print("## DA/DSR replies")
    let d = CountingDelegate()
    let t = Terminal(delegate: d, options: TerminalOptions(cols: 100, rows: 30))
    let q = "\u{1b}[c\u{1b}[>c\u{1b}[5n\u{1b}[6n"
    t.feed(text: q)
    print("feed 1x [DA1, DA2, DSR5, DSR6]: reply_calls=\(d.sendCalls) bytes=\(d.sent.count) -> \(String(decoding: d.sent, as: UTF8.self).debugDescription)")
    let vim = VimRun()
    vim.start("/usr/bin/vim", ["-u", "NONE", "-N", "/tmp/s2-vim-test.txt"])
    Thread.sleep(forTimeInterval: 2.0)
    let scr = vim.screen()
    let ms = vim.firstDrawNs == 0 ? -1 : Double(vim.firstDrawNs - vim.startNs) / 1e6
    print(String(format: "vim headless (no view attached): first_draw=%.0f ms reply_calls=%d reply_bytes=%d", ms, vim.replyCalls, vim.replyBytes))
    print("vim screen row0..2: \(scr.prefix(3)) last: \(scr.last ?? "")")
    vim.process.send(data: Array(":q!\r".utf8)[...])
    Thread.sleep(forTimeInterval: 0.5)
    print("vim exited=\(vim.exited)")
}

func writeFixtures(_ dir: String) {
    try? FileManager.default.createDirectory(atPath: dir, withIntermediateDirectories: true)
    var f: [(String, String)] = []
    f.append(("01-plain", "hello world\r\nsecond line\r\n\tTabbed\r\nend"))
    f.append(("02-sgr", "\u{1b}[31mred\u{1b}[0m \u{1b}[1;32mbold green\u{1b}[0m \u{1b}[38;5;200mc256\u{1b}[0m \u{1b}[38;2;10;20;30mtrue\u{1b}[0m\r\nnext"))
    f.append(("03-cursor", "\u{1b}[2J\u{1b}[5;10Hmid\u{1b}[2A\u{1b}[3Dup\u{1b}[H top\u{1b}[10;1Hbottom"))
    f.append(("04-wrap", String(repeating: "0123456789", count: 25) + "\r\nafter"))
    f.append(("05-scroll", (1...80).map { "line \($0)\r\n" }.joined()))
    f.append(("06-erase", "AAAAAAAAAA\r\nBBBBBBBBBB\r\nCCCCCCCCCC\u{1b}[2;5H\u{1b}[K\u{1b}[1;3H\u{1b}[1J\u{1b}[3;1H\u{1b}[2K x"))
    f.append(("07-region", "\u{1b}[2;5r\u{1b}[2;1H1\r\n2\r\n3\r\n4\r\n5\r\n6\r\n\u{1b}[r\u{1b}[10;1Hdone"))
    f.append(("08-altscreen", "main text\r\n\u{1b}[?1049h\u{1b}[HALT SCREEN\u{1b}[?1049lback"))
    f.append(("09-wide", "ab\u{4e2d}\u{6587}cd\u{1f600}x\r\nr\u{00e9}sum\u{00e9} \u{0111}\u{01b0}\u{1edd}ng"))
    f.append(("10-insdel", "abcdef\u{1b}[1;3H\u{1b}[2@XY\u{1b}[1;6H\u{1b}[2P\r\nL1\r\nL2\r\nL3\u{1b}[2;1H\u{1b}[L\u{1b}[M\u{1b}[M"))
    for (n, s) in f { FileManager.default.createFile(atPath: "\(dir)/\(n).bin", contents: Data(s.utf8)) }
}

func benchDump() {
    print("## grid dump SwiftTerm vs alacritty_terminal (80x24)")
    let dir = "fixtures"
    writeFixtures(dir)
    let files = (try? FileManager.default.contentsOfDirectory(atPath: dir).filter { $0.hasSuffix(".bin") }.sorted()) ?? []
    var ok = 0
    for f in files {
        let data = [UInt8](FileManager.default.contents(atPath: "\(dir)/\(f)")!)
        let d = CountingDelegate()
        let t = Terminal(delegate: d, options: TerminalOptions(cols: 80, rows: 24, scrollback: 3000))
        t.feed(buffer: data[...])
        let sw = screenText(t).map { $0 }.joined(separator: "\n")
        let name = String(f.dropLast(4))
        try? sw.write(toFile: "\(dir)/\(name).swiftterm.txt", atomically: true, encoding: .utf8)
        let p = Process()
        p.executableURL = URL(fileURLWithPath: "rust/target/release/alacdump")
        p.arguments = ["\(dir)/\(f)"]
        let pipe = Pipe()
        p.standardOutput = pipe
        try? p.run()
        let out = String(decoding: pipe.fileHandleForReading.readDataToEndOfFile(), as: UTF8.self)
        p.waitUntilExit()
        try? out.write(toFile: "\(dir)/\(name).alacritty.txt", atomically: true, encoding: .utf8)
        let a = out.trimmingCharacters(in: .newlines)
        let b = sw.trimmingCharacters(in: .newlines)
        let same = a == b
        if same { ok += 1 }
        print("\(name): \(same ? "MATCH" : "DIFF")")
    }
    print("match \(ok)/\(files.count)")
}

switch mode {
case "ffi": benchFfi()
case "feed": benchFeed()
case "dsr": benchDsr()
case "dump": benchDump()
default:
    benchFfi(); benchFeed(); benchDsr(); benchDump()
}
