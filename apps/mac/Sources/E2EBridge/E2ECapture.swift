import AppKit
import Foundation
import OrreryBridge

@MainActor
enum E2ECapture {
    static func safeName(_ name: String) -> String {
        let ok = name.unicodeScalars.map { CharacterSet.alphanumerics.contains($0) || "._-".unicodeScalars.contains($0) ? Character($0) : "_" }
        let s = String(ok).trimmingCharacters(in: CharacterSet(charactersIn: "."))
        return s.isEmpty ? "shot" : s
    }

    static func save(window: NSWindow, bounds: E2EBounds?, scale: Double?, outDir: URL, name: String) throws(E2EFailure) -> JSONValue {
        guard let view = window.contentView else { throw .notFound("window has no content") }
        var rect = view.bounds
        if let b = bounds {
            let screen = CGRect(x: window.frame.minX + b.x, y: window.frame.maxY - b.y - b.h, width: b.w, height: b.h)
            let inWindow = window.convertFromScreen(screen)
            rect = view.convert(inWindow, from: nil).intersection(view.bounds)
            if rect.isNull || rect.isEmpty { throw E2EFailure(.offscreen, "element is outside the window") }
        }
        guard let rep = view.bitmapImageRepForCachingDisplay(in: rect) else { throw .badArgs("cannot allocate bitmap") }
        view.cacheDisplay(in: rect, to: rep)
        var out = rep
        if let s = scale, s > 0, abs(s - 1) > 0.001, let cg = rep.cgImage {
            let w = max(1, Int((Double(cg.width) * s).rounded()))
            let h = max(1, Int((Double(cg.height) * s).rounded()))
            if let ctx = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpaceCreateDeviceRGB(), bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) {
                ctx.interpolationQuality = .high
                ctx.draw(cg, in: CGRect(x: 0, y: 0, width: w, height: h))
                if let scaled = ctx.makeImage() { out = NSBitmapImageRep(cgImage: scaled) }
            }
        }
        guard let png = out.representation(using: .png, properties: [:]) else { throw .badArgs("cannot encode png") }
        do {
            try FileManager.default.createDirectory(at: outDir, withIntermediateDirectories: true)
            let url = outDir.appendingPathComponent("\(safeName(name)).png")
            try png.write(to: url, options: .atomic)
            return .obj(["path": .string(url.path), "w": .number(Double(out.pixelsWide)), "h": .number(Double(out.pixelsHigh))])
        } catch {
            throw .badArgs("cannot write screenshot: \(error.localizedDescription)")
        }
    }
}
