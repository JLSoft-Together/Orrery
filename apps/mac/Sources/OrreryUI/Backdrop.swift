import SwiftUI
import CoreGraphics
import Synchronization
import OrreryBridge

public enum SkyTileCache {
    struct Key: Hashable {
        let layer: String
        let scale: Int
    }

    private static let store = Mutex<[Key: CGImage]>([:])
    private static let builds = Mutex(0)

    public static var buildCount: Int { builds.withLock { $0 } }

    public static func clamp(_ scale: CGFloat) -> Int {
        min(4, max(1, Int(scale.rounded(.up))))
    }

    public static func image(layer: String, scale: Int) -> CGImage? {
        let key = Key(layer: layer, scale: scale)
        if let hit = store.withLock({ $0[key] }) { return hit }
        guard let tile = MotionBridge.skyRasterize(layer: layer, scale: scale), let image = make(tile) else { return nil }
        builds.withLock { $0 += 1 }
        store.withLock { $0[key] = image }
        return image
    }

    public static func reset() {
        store.withLock { $0.removeAll() }
        builds.withLock { $0 = 0 }
    }

    static func make(_ tile: SkyTile) -> CGImage? {
        guard tile.width > 0, tile.height > 0, tile.rgba.count == tile.width * tile.height * 4,
              let provider = CGDataProvider(data: tile.rgba as CFData) else { return nil }
        return CGImage(
            width: tile.width, height: tile.height,
            bitsPerComponent: 8, bitsPerPixel: 32, bytesPerRow: tile.width * 4,
            space: CGColorSpace(name: CGColorSpace.sRGB) ?? CGColorSpaceCreateDeviceRGB(),
            bitmapInfo: CGBitmapInfo(rawValue: CGImageAlphaInfo.last.rawValue),
            provider: provider, decode: nil, shouldInterpolate: false, intent: .defaultIntent
        )
    }
}

public struct SkyQuad: Equatable, Sendable {
    public let layer: String
    public let rect: CGRect
}

public enum SkyPlan {
    public static func quads(size: CGSize, scale: Int, starsOn: Bool, dark: Bool) -> [SkyQuad] {
        guard size.width > 0, size.height > 0 else { return [] }
        let px = (Int((size.width * CGFloat(scale)).rounded(.up)), Int((size.height * CGFloat(scale)).rounded(.up)))
        var out: [SkyQuad] = []
        for layer in MotionBridge.skyLayers(starsOn: starsOn, dark: dark) {
            guard let grid = MotionBridge.skyTileGrid(widthPx: px.0, heightPx: px.1, layer: layer.name, scale: scale) else { continue }
            let tw = CGFloat(layer.tileW)
            let th = CGFloat(layer.tileH)
            for r in 0..<grid.rows {
                for c in 0..<grid.cols {
                    out.append(SkyQuad(layer: layer.name, rect: CGRect(x: CGFloat(c) * tw, y: CGFloat(r) * th, width: tw, height: th)))
                }
            }
        }
        return out
    }
}

public struct SkyBackdrop: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.displayScale) private var displayScale

    public init() {}

    public var body: some View {
        let dark = theme.palette.isDark
        let on = theme.starsOn
        let scale = SkyTileCache.clamp(displayScale)
        Canvas(opaque: false, rendersAsynchronously: false) { ctx, size in
            guard on else { return }
            var resolved: [String: GraphicsContext.ResolvedImage] = [:]
            for quad in SkyPlan.quads(size: size, scale: scale, starsOn: on, dark: dark) {
                if resolved[quad.layer] == nil, let cg = SkyTileCache.image(layer: quad.layer, scale: scale) {
                    resolved[quad.layer] = ctx.resolve(Image(decorative: cg, scale: CGFloat(scale)))
                }
                if let image = resolved[quad.layer] { ctx.draw(image, in: quad.rect) }
            }
        }
        .allowsHitTesting(false)
        .accessibilityHidden(true)
        .kitID("backdrop", "sky")
    }
}
