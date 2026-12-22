import CoreGraphics
import Foundation
import ImageIO

public struct PreviewImage: @unchecked Sendable {
    public var image: CGImage
    public var width: Int
    public var height: Int
    public var bytes: Int64

    public static let maxBytes = 16 << 20
    public static let maxPixels = 64_000_000
    static let maxSide = 2048

    public static func decode(_ data: Data) -> PreviewImage? {
        guard data.count <= maxBytes, let source = CGImageSourceCreateWithData(data as CFData, nil),
              let props = CGImageSourceCopyPropertiesAtIndex(source, 0, nil) as? [CFString: Any],
              let w = props[kCGImagePropertyPixelWidth] as? Int, let h = props[kCGImagePropertyPixelHeight] as? Int,
              w > 0, h > 0, w <= maxPixels / h else { return nil }
        let options: [CFString: Any] = [
            kCGImageSourceCreateThumbnailFromImageAlways: true,
            kCGImageSourceCreateThumbnailWithTransform: true,
            kCGImageSourceThumbnailMaxPixelSize: min(max(w, h), maxSide),
        ]
        guard let image = CGImageSourceCreateThumbnailAtIndex(source, 0, options as CFDictionary) else { return nil }
        return PreviewImage(image: image, width: w, height: h, bytes: Int64(data.count))
    }

    public enum FileOutcome: Sendable {
        case ready(PreviewImage), tooLarge, outside, failed
    }

    public static func file(_ path: String, root: String) async -> FileOutcome {
        await Task.detached(priority: .userInitiated) { () -> FileOutcome in
            guard RenderRules.inside(path, root: root) else { return .outside }
            let attrs = try? FileManager.default.attributesOfItem(atPath: URL(fileURLWithPath: path).resolvingSymlinksInPath().path)
            guard attrs?[.type] as? FileAttributeType == .typeRegular, let size = attrs?[.size] as? Int64 else { return .failed }
            if size > Int64(maxBytes) { return .tooLarge }
            guard let data = try? Data(contentsOf: URL(fileURLWithPath: path)), let out = decode(data) else { return .failed }
            return .ready(out)
        }.value
    }

    public static func isLoopback(_ url: URL) -> Bool {
        url.scheme?.lowercased() == "http" && ["127.0.0.1", "localhost", "::1"].contains(url.host() ?? "")
    }

    public static func fetch(_ url: URL) async -> Data? {
        guard isLoopback(url) else { return nil }
        let config = URLSessionConfiguration.ephemeral
        config.timeoutIntervalForRequest = 10
        config.timeoutIntervalForResource = 15
        config.connectionProxyDictionary = [:]
        let session = URLSession(configuration: config)
        defer { session.finishTasksAndInvalidate() }
        guard let (data, response) = try? await session.data(from: url), (response as? HTTPURLResponse)?.statusCode == 200, data.count <= maxBytes else { return nil }
        return data
    }
}
