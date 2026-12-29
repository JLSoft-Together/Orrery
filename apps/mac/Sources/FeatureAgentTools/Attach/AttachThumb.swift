import CoreGraphics
import Foundation
import ImageIO
import OrreryUI
import SwiftUI

struct AttachThumb: @unchecked Sendable {
    let image: CGImage

    static let maxSide = 256
    static let maxBytes = 32 << 20
    static let maxPixels = 64_000_000

    static func load(_ path: String) async -> AttachThumb? {
        await Task.detached(priority: .userInitiated) { decode(path) }.value
    }

    static func decode(_ path: String) -> AttachThumb? {
        let url = URL(fileURLWithPath: path).resolvingSymlinksInPath()
        guard let attrs = try? FileManager.default.attributesOfItem(atPath: url.path),
              attrs[.type] as? FileAttributeType == .typeRegular,
              let size = attrs[.size] as? Int64, size <= Int64(maxBytes),
              let source = CGImageSourceCreateWithURL(url as CFURL, nil),
              let props = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let w = props[kCGImagePropertyPixelWidth] as? Int, let h = props[kCGImagePropertyPixelHeight] as? Int,
              w > 0, h > 0, w <= maxPixels / h else { return nil }
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: min(max(w, h), maxSide),
        ]
        return CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary).map(AttachThumb.init(image:))
    }
}

struct AttachThumbView: View {
    @Environment(ThemeStore.self) private var theme
    @State private var thumb: AttachThumb?
    let path: String

    var body: some View {
        ZStack {
            if let thumb {
                Image(decorative: thumb.image, scale: 1).resizable().scaledToFit()
            } else {
                KitIcon(.file, size: .xl, tone: .tertiary)
            }
        }
        .frame(width: Size.thumb, height: Size.thumb)
        .background(theme.palette.sunken.color)
        .clipShape(KitShape.control)
        .accessibilityHidden(true)
        .task(id: path) { thumb = await AttachThumb.load(path) }
    }
}
