import AppKit
import SwiftUI
import XCTest
import OrreryUI
@testable import AppShell

final class MemoryBoundsPort: WindowBoundsPort, @unchecked Sendable {
    var value: PixelBounds?
    var saves = 0
    func load() -> PixelBounds? { value }
    func save(_ bounds: PixelBounds) {
        value = bounds
        saves += 1
    }
}

@MainActor
final class WindowLifecycleTests: XCTestCase {
    func makeMain(port: MemoryBoundsPort = MemoryBoundsPort(), visibility: @escaping (Bool, Bool) -> Void = { _, _ in }) -> MainWindowController {
        MainWindowController(content: NSHostingView(rootView: Text("x")), background: .black, appearance: nil, toolbar: nil, port: port, onVisibility: visibility, onChrome: {})
    }

    func testPolicyTable() {
        XCTAssertEqual(WindowPolicy.close(isMain: true), .hide)
        XCTAssertEqual(WindowPolicy.close(isMain: false), .close)
        XCTAssertEqual(WindowPolicy.reopen(hasVisibleWindows: false), .showMain)
        XCTAssertEqual(WindowPolicy.reopen(hasVisibleWindows: true), .none)
        XCTAssertFalse(WindowPolicy.terminateAfterLastWindowClosed())
        XCTAssertFalse(WindowPolicy.showOnLaunch(args: ["--hidden"]))
        XCTAssertTrue(WindowPolicy.showOnLaunch(args: ["agent-monitor://x"]))
    }

    func testTitlebarFitsInThirtySixWithNativeLights() {
        let c = makeMain()
        let w = c.window
        XCTAssertNil(w.toolbar)
        XCTAssertTrue(w.styleMask.contains(.fullSizeContentView))
        XCTAssertTrue(w.titlebarAppearsTransparent)
        XCTAssertEqual(w.titleVisibility, .hidden)
        let native = w.frame.height - w.contentLayoutRect.height
        XCTAssertLessThanOrEqual(native, Dim.Frame.titleBar)
        for kind in [NSWindow.ButtonType.closeButton, .miniaturizeButton, .zoomButton] {
            let b = try? XCTUnwrap(w.standardWindowButton(kind))
            XCTAssertNotNil(b)
            XCTAssertLessThanOrEqual(b?.frame.maxY ?? .infinity, Dim.Frame.titleBar)
        }
        XCTAssertTrue(w.collectionBehavior.contains(.fullScreenPrimary))
        XCTAssertTrue(w.styleMask.contains(.resizable))
    }

    func testMainWindowSpec() {
        let c = makeMain()
        XCTAssertEqual(c.window.minSize, WindowSpec.mainMin)
        XCTAssertTrue(c.window.collectionBehavior.contains(.fullScreenPrimary))
        XCTAssertEqual(c.window.tabbingMode, .disallowed)
        XCTAssertFalse(c.window.isReleasedWhenClosed)
        XCTAssertEqual(c.window.contentRect(forFrameRect: c.window.frame).size, WindowSpec.main)
    }

    func testCloseHidesAndReopenShowsSameWindow() {
        let c = makeMain()
        c.show()
        XCTAssertTrue(c.window.isVisible)
        XCTAssertFalse(c.windowShouldClose(c.window))
        XCTAssertFalse(c.window.isVisible)
        c.show()
        XCTAssertTrue(c.window.isVisible)
        c.window.orderOut(nil)
    }

    func testCloseSavesBoundsThroughPort() {
        let port = MemoryBoundsPort()
        let c = makeMain(port: port)
        _ = c.windowShouldClose(c.window)
        XCTAssertEqual(port.saves, 1)
        XCTAssertNotNil(port.value)
        XCTAssertGreaterThan(port.value?.width ?? 0, 0)
    }

    func testRestoreAppliesSavedSizeAndFallsBackWhenOffScreen() {
        let screens = ScreenSpec.current()
        guard let s = screens.first else { return }
        let ph = WindowGeometry.primaryHeight(screens)
        let top = WindowGeometry.topLeft(s.frame, primaryHeight: ph)
        let w = Int(600 * s.scale), h = Int(500 * s.scale)
        let port = MemoryBoundsPort()
        port.value = PixelBounds(x: Int((top.minX + 20) * s.scale), y: Int((top.minY + 40) * s.scale), width: w, height: h, maximized: false)
        let c = makeMain(port: port)
        XCTAssertEqual(c.window.contentRect(forFrameRect: c.window.frame).width, 600, accuracy: 1)
        let off = MemoryBoundsPort()
        off.value = PixelBounds(x: 90000, y: 90000, width: w, height: h, maximized: false)
        let d = makeMain(port: off)
        XCTAssertEqual(d.window.contentRect(forFrameRect: d.window.frame).size, WindowSpec.main)
    }

    func testCompactIsSingleInstanceAndClosesForReal() {
        var closed = 0
        let c = CompactWindowController(make: { NSHostingView(rootView: Text("c")) }, style: { (.black, nil) }, title: { "Compact" })
        c.onClose = { closed += 1 }
        c.show()
        let first = c.window
        XCTAssertEqual(first?.minSize, WindowSpec.compactMin)
        XCTAssertEqual(first?.contentRect(forFrameRect: first!.frame).size, WindowSpec.compact)
        XCTAssertTrue(first?.collectionBehavior.contains(.fullScreenAuxiliary) ?? false)
        c.show()
        XCTAssertTrue(c.window === first)
        c.close()
        XCTAssertFalse(c.isOpen)
        XCTAssertEqual(closed, 1)
        c.show()
        XCTAssertTrue(c.isOpen)
        XCTAssertFalse(c.window === first)
        c.close()
    }

    func testMenuSurvivesHostedSwiftUIWindows() {
        let spec = MenuSpec.decode("""
        {"menus":[{"id":"file","titleKey":"menu.file","entries":[
          {"kind":"item","commandId":"wsNew","titleKey":"menu.cmd.wsNew","shortcut":{"mods":["Mod"],"code":"KeyT"},"enabled":true,"check":null}]}]}
        """)!
        final class Sink: NSObject { @objc func run(_ sender: NSMenuItem) {} }
        let sink = Sink()
        let menu = NSMenu()
        for i in MenuSpecBuilder.build(spec, target: sink, action: #selector(Sink.run(_:))) { menu.addItem(i) }
        NSApp.mainMenu = menu
        let main = makeMain()
        main.show()
        let compact = CompactWindowController(make: { NSHostingView(rootView: Text("c").onAppear {}) }, style: { (.black, nil) }, title: { "c" })
        compact.show()
        RunLoop.main.run(until: Date().addingTimeInterval(0.3))
        main.window.orderOut(nil)
        compact.close()
        main.show()
        RunLoop.main.run(until: Date().addingTimeInterval(0.1))
        XCTAssertTrue(NSApp.mainMenu === menu)
        XCTAssertEqual(NSApp.mainMenu?.items.count, 1)
        XCTAssertEqual(NSApp.mainMenu?.items.first?.submenu?.items.first?.representedObject as? String, "wsNew")
        main.window.orderOut(nil)
    }
}
