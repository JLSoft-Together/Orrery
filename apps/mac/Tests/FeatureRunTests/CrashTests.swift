import XCTest
@testable import FeatureRun

final class CrashTests: XCTestCase {
    private func logcat(_ text: String, _ tag: String, _ at: Double) -> RunLogLine {
        RunLogLine(stream: "logcat", text: text, level: "E", tag: tag, at: at)
    }

    private func app(_ text: String) -> RunLogLine {
        RunLogLine(stream: "app", text: text, at: 2000)
    }

    private func fatal(_ at: Double) -> [RunLogLine] {
        let t = "AndroidRuntime"
        return [
            logcat("Sending token=abc to user@example.com", "NetClient", at),
            logcat("FATAL EXCEPTION: main", t, at),
            logcat("Process: com.example.shop, PID: 12345", t, at),
            logcat("java.lang.RuntimeException: Unable to start activity ComponentInfo{com.example.shop/.Main}: boom", t, at),
            logcat("\tat android.app.ActivityThread.performLaunchActivity(ActivityThread.java:3449)", t, at),
            logcat("Caused by: java.lang.IllegalStateException: cart missing", t, at),
            logcat("\tat com.example.shop.ui.MainActivity.onCreate(MainActivity.kt:42)", t, at),
            logcat("\tat com.example.shop.cart.CartRepo$load$1.invoke(CartRepo.kt:17)", t, at),
            logcat("\t... 11 more", t, at),
            logcat("Sending signal. PID: 12345 SIG: 9", "Process", at),
        ]
    }

    private func flutter() -> [RunLogLine] {
        let rule = String(repeating: "═", count: 100)
        let open = "══╡ EXCEPTION CAUGHT BY WIDGETS LIBRARY ╞" + String(repeating: "═", count: 60)
        return [
            "Reloaded 1 of 512 libraries", open,
            "The following _Exception was thrown building HomePage(dirty):",
            "Exception: boom", "",
            "When the exception was thrown, this was the stack:",
            "#0      _HomePageState.build (package:shop/home/home_page.dart:105:5)",
            "#1      StatefulElement.build (package:flutter/src/widgets/framework.dart:5592:27)",
            rule, "next line",
        ].map(app)
    }

    private func unhandled() -> [RunLogLine] {
        [
            "I/flutter (12345): [ERROR:flutter/runtime/dart_vm_initializer.cc(41)] Unhandled Exception: Bad state: no element",
            "#0      ListBase.first (dart:collection/list.dart:167:5)",
            "#1      loadOrders (package:shop/orders/orders.dart:12:3)",
            "<asynchronous suspension>",
            "Done",
        ].map(app)
    }

    func testReadsAndroidFatalException() {
        let blocks = Crash.blocks(fatal(1000))
        XCTAssertEqual(blocks.count, 1)
        let b = blocks[0]
        XCTAssertEqual(b.kind, .crash)
        XCTAssertEqual([b.start, b.len], [1, 8])
        XCTAssertEqual(b.exception, "java.lang.RuntimeException")
        XCTAssertEqual(b.causes.map { "\($0.0)|\($0.1)" }, ["java.lang.IllegalStateException|cart missing"])
        XCTAssertEqual(b.frames.map(\.symbol), ["android.app.ActivityThread.performLaunchActivity", "com.example.shop.ui.MainActivity.onCreate", "com.example.shop.cart.CartRepo$load$1.invoke"])
        XCTAssertEqual(b.frames[1].file, "MainActivity.kt")
        XCTAssertEqual(b.frames[1].line, 42)
    }

    func testParsesRawThreadtimeAndBriefLines() {
        let raw = [
            app("10-29 12:03:41.123 12345 12345 E AndroidRuntime: FATAL EXCEPTION: main"),
            app("10-29 12:03:41.123 12345 12345 E AndroidRuntime: java.lang.NullPointerException"),
            app("E/AndroidRuntime(12345): \tat com.example.shop.App.onCreate(App.java:9)"),
        ]
        let blocks = Crash.blocks(raw)
        XCTAssertEqual(blocks.count, 1)
        XCTAssertEqual(blocks[0].exception, "java.lang.NullPointerException")
        XCTAssertEqual(blocks[0].message, "")
        XCTAssertEqual(blocks[0].frames.count, 1)
    }

    func testReadsAnr() {
        let t = "ActivityManager"
        let lines = [
            logcat("ANR in com.example.shop (com.example.shop/.ui.MainActivity)", t, 1),
            logcat("PID: 12345", t, 1),
            logcat("Reason: Input dispatching timed out", t, 1),
            logcat("other", "Choreographer", 1),
        ]
        let b = Crash.blocks(lines)[0]
        XCTAssertEqual(b.kind, .anr)
        XCTAssertEqual(b.exception, "ANR in com.example.shop")
        XCTAssertEqual(b.message, "Input dispatching timed out")
        XCTAssertEqual(b.len, 3)
    }

    func testReadsFlutterCaughtBlock() {
        let blocks = Crash.blocks(flutter())
        XCTAssertEqual(blocks.count, 1)
        let b = blocks[0]
        XCTAssertEqual(b.kind, .flutterError)
        XCTAssertEqual([b.exception, b.message], ["_Exception", "Exception: boom"])
        XCTAssertEqual([b.start, b.len], [1, 8])
        XCTAssertEqual(b.frames.map { "\($0.file):\($0.line):\($0.col)" }, ["home/home_page.dart:105:5", "src/widgets/framework.dart:5592:27"])
    }

    func testReadsUnhandledDartException() {
        let blocks = Crash.blocks(unhandled())
        XCTAssertEqual(blocks.count, 1)
        let b = blocks[0]
        XCTAssertEqual([b.exception, b.message], ["Bad state", "no element"])
        XCTAssertEqual([b.frames.count, b.len], [2, 4])
        XCTAssertEqual(b.frames[0].symbol, "ListBase.first")
    }

    func testFindsNothingInOrdinaryOutput() {
        XCTAssertTrue(Crash.blocks([app("Exception handling is fine"), logcat("All good", "MyTag", 1)]).isEmpty)
        XCTAssertTrue(Crash.blocks([]).isEmpty)
    }

    func testGroupsRepeatsNewestFirst() {
        var lines = fatal(1000)
        lines += unhandled()
        lines += fatal(5000)
        let groups = Crash.group(Crash.blocks(lines))
        XCTAssertEqual(groups.map(\.count), [2, 1])
        XCTAssertEqual(groups[0].kind, .crash)
        XCTAssertEqual([groups[0].firstAt, groups[0].lastAt], [1000, 5000])
        XCTAssertEqual([groups[0].firstIndex, groups[0].lastIndex], [1, 16])
        XCTAssertEqual(groups[1].kind, .flutterError)
    }

    func testFrameParsers() {
        let f = CrashParse.jvmFrame("\tat com.example.shop.cart.CartRepo$load$1.invoke(CartRepo.kt:17)")
        XCTAssertEqual(f?.symbol, "com.example.shop.cart.CartRepo$load$1.invoke")
        XCTAssertEqual(f?.line, 17)
        XCTAssertEqual(CrashParse.jvmFrame("at Native.method(Native Method)")?.line, 0)
        XCTAssertNil(CrashParse.jvmFrame("Caused by: x"))
        let d = CrashParse.dartFrame("#1      loadOrders (package:shop/orders/orders.dart:12:3)")
        XCTAssertEqual([d?.file ?? "", d?.symbol ?? ""], ["orders/orders.dart", "loadOrders"])
        XCTAssertEqual([d?.line, d?.col], [12, 3])
        XCTAssertEqual(CrashParse.dartFrame("#0      main (file:///C:/work/shop/lib/main.dart:7:3)")?.file, "C:/work/shop/lib/main.dart")
        XCTAssertEqual(CrashParse.dartFrame("#0 x (dart:async)")?.line, 0)
        XCTAssertNil(CrashParse.dartFrame("plain"))
        XCTAssertEqual(CrashParse.threadtime("10-29 12:03:41.123 12345 12346 E MyTag  : hello: x")?.1, "hello: x")
        XCTAssertNil(CrashParse.threadtime("not a log line"))
        XCTAssertEqual(CrashParse.brief("I/flutter (12345): [ERROR] x")?.0, "flutter")
        XCTAssertNil(CrashParse.brief("X/Tag: msg"))
        XCTAssertEqual(CrashParse.thrown("The following assertion was thrown x"), "Assertion")
        XCTAssertTrue(CrashParse.isMore("\t... 11 more"))
        XCTAssertFalse(CrashParse.isMore("... more"))
    }

    func testPromptCarriesAtMost30Lines() {
        let g = CrashGroup(key: "k", kind: .crash, exception: "java.lang.NPE", message: "boom", count: 2, firstIndex: 0, lastIndex: 0, firstAt: 0, lastAt: 0)
        let p = Crash.prompt(g, lines: (0..<50).map { "at f\($0)" })
        XCTAssertTrue(p.hasPrefix("App crashed (crash, 2x): java.lang.NPE boom"))
        XCTAssertEqual(p.split(separator: "\n").filter { $0.hasPrefix("at f") }.count, 30)
        XCTAssertFalse(p.hasSuffix("\n"))
    }
}
