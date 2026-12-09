import CoreGraphics

public func hitInRegions(_ point: CGPoint, _ rects: [CGRect]) -> Bool {
    rects.contains { $0.contains(point) }
}

public func maskPath(_ rects: [CGRect]) -> CGPath {
    let path = CGMutablePath()
    for r in rects where !r.isEmpty { path.addRect(r) }
    return path
}

public func regionsEqual(_ a: [CGRect], _ b: [CGRect], tolerance: CGFloat = 0.5) -> Bool {
    guard a.count == b.count else { return false }
    return zip(a, b).allSatisfy { x, y in
        abs(x.minX - y.minX) <= tolerance && abs(x.minY - y.minY) <= tolerance
            && abs(x.width - y.width) <= tolerance && abs(x.height - y.height) <= tolerance
    }
}

public func maxRectDeviation(_ a: CGRect, _ b: CGRect) -> CGFloat {
    max(abs(a.minX - b.minX), abs(a.minY - b.minY), abs(a.width - b.width), abs(a.height - b.height))
}

public func splitPanes(width: CGFloat, height: CGFloat, gap: CGFloat, splitter: CGFloat) -> (web: [CGRect], native: [CGRect]) {
    let leftW = max(0, splitter - gap / 2)
    let rightX = splitter + gap / 2
    let rightW = max(0, width - rightX)
    let half = (height - gap) / 2
    let web = [
        CGRect(x: 0, y: 0, width: leftW, height: height),
        CGRect(x: rightX, y: 0, width: rightW, height: half),
        CGRect(x: rightX, y: half + gap, width: rightW, height: half),
    ]
    let native = [
        CGRect(x: leftW, y: 0, width: gap, height: height),
        CGRect(x: rightX, y: half, width: rightW, height: gap),
    ]
    return (web, native)
}
