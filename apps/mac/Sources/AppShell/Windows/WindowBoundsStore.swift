import AppKit

protocol WindowBoundsPort: Sendable {
    func load() -> PixelBounds?
    func save(_ bounds: PixelBounds)
}

final class DefaultsBoundsPort: WindowBoundsPort, @unchecked Sendable {
    static let key = "ccm.mac.window.bounds.v1"
    private let defaults: UserDefaults
    private let key: String

    init(defaults: UserDefaults = .standard, key: String = DefaultsBoundsPort.key) {
        self.defaults = defaults
        self.key = key
    }

    func load() -> PixelBounds? {
        defaults.data(forKey: key).flatMap { try? JSONDecoder().decode(PixelBounds.self, from: $0) }
    }

    func save(_ bounds: PixelBounds) {
        if let data = try? JSONEncoder().encode(bounds) { defaults.set(data, forKey: key) }
    }
}

extension ScreenSpec {
    @MainActor static func current() -> [ScreenSpec] {
        NSScreen.screens.map { ScreenSpec(frame: $0.frame, visible: $0.visibleFrame, scale: $0.backingScaleFactor) }
    }
}

@MainActor
final class WindowBoundsKeeper {
    private let port: any WindowBoundsPort
    private let screens: @MainActor () -> [ScreenSpec]
    private var last: PixelBounds?

    init(port: any WindowBoundsPort, screens: @escaping @MainActor () -> [ScreenSpec] = { ScreenSpec.current() }) {
        self.port = port
        self.screens = screens
        last = port.load()
    }

    func restore(_ window: NSWindow) {
        guard let b = last else {
            window.center()
            return
        }
        let deco = Self.decoration(window)
        guard var frame = WindowGeometry.toFrame(b, decoration: deco, screens: screens()) else {
            window.center()
            return
        }
        let lo = window.minSize
        frame.size.width = max(frame.width, lo.width)
        frame.size.height = max(frame.height, lo.height + deco)
        window.setFrame(frame, display: false)
        if b.maximized, !window.isZoomed { window.zoom(nil) }
    }

    func save(_ window: NSWindow) {
        if window.styleMask.contains(.fullScreen) || window.isMiniaturized { return }
        var next = last ?? PixelBounds(x: 0, y: 0, width: 0, height: 0, maximized: false)
        if window.isZoomed {
            next.maximized = true
            if last == nil { return }
        } else if let fresh = WindowGeometry.fromFrame(window.frame, decoration: Self.decoration(window), maximized: false, screens: screens()) {
            next = fresh
        }
        guard next != last else { return }
        last = next
        port.save(next)
    }

    static func decoration(_ window: NSWindow) -> CGFloat {
        window.frame.height - window.contentRect(forFrameRect: window.frame).height
    }
}
