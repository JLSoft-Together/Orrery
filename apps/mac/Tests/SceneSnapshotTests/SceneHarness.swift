import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

struct SceneSpec {
    var id: String
    var longText = false
    var width = 1280
    var height = 800
    var themes: [ThemeId]? = nil
    var settle = 0.15
}

@MainActor
enum SceneHarness {
    static let themes: [ThemeId] = [.orreryLight, .orreryDark, .galaxy]
    static let baselineDir = URL(fileURLWithPath: #filePath).deletingLastPathComponent().appendingPathComponent("baseline")

    static var env: [String: String] { ProcessInfo.processInfo.environment }

    static func locales(_ spec: SceneSpec) -> [AppLanguage] {
        if let only = env["ORRERY_SCENES_LOCALES"] {
            return only.split(separator: ",").compactMap { AppLanguage(rawValue: String($0)) }
        }
        return spec.longText ? [.vi, .en] : [.vi]
    }

    static func name(_ spec: SceneSpec, _ theme: ThemeId, _ locale: AppLanguage) -> String {
        "\(spec.id)--\(theme.rawValue)--\(locale.rawValue)--\(spec.width)"
    }

    static func wanted(_ name: String) -> Bool {
        guard let only = env["ORRERY_SCENES_ONLY"], !only.isEmpty else { return true }
        return only.split(separator: ",").contains(Substring(name))
    }

    static func host<V: View>(_ id: ThemeId, spec: SceneSpec, @ViewBuilder _ content: () -> V) -> NSView {
        let size = CGSize(width: spec.width, height: spec.height)
        let store = ThemeStore(defaults: SnapDefaults.make("scene"), override: id.rawValue, osReducedMotion: true)
        let root = content()
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.canvas)
            .themed(store)
            .environment(\.displayScale, 1)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        let appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.appearance = appearance
        view.frame = CGRect(origin: .zero, size: size)
        let window = NSWindow(contentRect: view.frame, styleMask: [.borderless], backing: .buffered, defer: false)
        window.contentView = view
        window.appearance = appearance
        keep.append(window)
        view.layoutSubtreeIfNeeded()
        RunLoop.main.run(until: Date().addingTimeInterval(spec.settle))
        view.layoutSubtreeIfNeeded()
        return view
    }

    static var keep: [NSWindow] = []

    static func render(_ view: NSView) -> NSImage? {
        let size = view.bounds.size
        guard let rep = NSBitmapImageRep(
            bitmapDataPlanes: nil, pixelsWide: Int(size.width), pixelsHigh: Int(size.height), bitsPerSample: 8, samplesPerPixel: 4,
            hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0
        ) else { return nil }
        rep.size = size
        view.cacheDisplay(in: view.bounds, to: rep)
        let image = NSImage(size: size)
        image.addRepresentation(rep)
        return image
    }

    static func png(_ image: NSImage) -> Data? {
        guard let rep = image.representations.first as? NSBitmapImageRep else { return nil }
        return rep.representation(using: .png, properties: [:])
    }

    static let diffing = Snapshotting<NSView, NSImage>.image(precision: 0.997, perceptualPrecision: 0.98).diffing

    static func run<V: View>(
        _ spec: SceneSpec, file: StaticString = #filePath, line: UInt = #line,
        content: (AppLanguage, ThemeId) async -> V
    ) async {
        let out = env["ORRERY_SCENES_OUT"].map { URL(fileURLWithPath: $0) }
        let record = env["ORRERY_SNAP_RECORD"] == "1"
        let fm = FileManager.default
        for locale in locales(spec) {
            for theme in spec.themes ?? themes {
                let name = name(spec, theme, locale)
                guard wanted(name) else { continue }
                L.language = locale
                let body = await content(locale, theme)
                let view = host(theme, spec: spec) { body }
                guard let image = render(view), let data = png(image) else {
                    XCTFail("render failed \(name)", file: file, line: line)
                    continue
                }
                for r in DialogAudit.inspect(view) {
                    if env["ORRERY_TAB_AUDIT"] == "1" { print("AUDIT \(spec.id) stops=\(r.stops) missing=\(r.missing)") }
                    XCTAssertEqual(r.missing, [], "\(name): controls skipped by Tab", file: file, line: line)
                }
                if let out {
                    try? fm.createDirectory(at: out, withIntermediateDirectories: true)
                    try? data.write(to: out.appendingPathComponent("\(name).png"))
                    continue
                }
                let target = baselineDir.appendingPathComponent("\(name).png")
                if record {
                    try? fm.createDirectory(at: baselineDir, withIntermediateDirectories: true)
                    try? data.write(to: target)
                    continue
                }
                guard let old = try? Data(contentsOf: target) else {
                    XCTFail("no baseline \(name); record with ORRERY_SNAP_RECORD=1", file: file, line: line)
                    continue
                }
                if let (message, attachments) = diffing.diff(diffing.fromData(old), image) {
                    XCTFail("\(name): \(message)", file: file, line: line)
                    for a in attachments { XCTContext.runActivity(named: name) { $0.add(a) } }
                }
            }
        }
        keep.removeAll()
    }
}
