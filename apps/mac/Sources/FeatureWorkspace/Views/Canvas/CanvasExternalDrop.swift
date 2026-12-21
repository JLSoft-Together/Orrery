import SwiftUI
import UniformTypeIdentifiers
import OrreryBridge
import OrreryUI

@MainActor
@Observable
final class ExternalDropModel {
    private(set) var hit: CanvasDropHit?
    private(set) var pointer: CGPoint = .zero

    func update(_ point: CGPoint, rects: [String: CGRect]) {
        pointer = point
        let next = CanvasDropGeometry.hit(at: point, rects: rects)
        if next != hit { hit = next }
    }

    func clear() {
        if hit != nil { hit = nil }
    }
}

struct CanvasDropDelegate: DropDelegate {
    let model: WorkspaceModel
    let drop: ExternalDropModel
    let rects: [String: CGRect]
    let spring: TabSpringDriver
    let tabFrames: TabFrameBook

    func validateDrop(info: DropInfo) -> Bool {
        info.hasItemsConforming(to: [.plainText])
    }

    func dropEntered(info: DropInfo) {
        drop.update(info.location, rects: rects)
        springHover(info.location)
    }

    func dropUpdated(info: DropInfo) -> DropProposal? {
        drop.update(info.location, rects: rects)
        springHover(info.location)
        return DropProposal(operation: .copy)
    }

    func dropExited(info: DropInfo) {
        drop.clear()
        spring.cancel()
    }

    private func springHover(_ point: CGPoint) {
        spring.hover(TabSpring.target(at: point, frames: tabFrames.frames, excluding: nil))
    }

    func performDrop(info: DropInfo) -> Bool {
        spring.cancel()
        let hit = CanvasDropGeometry.hit(at: info.location, rects: rects)
        drop.clear()
        guard let hit, let zone = hit.zone, let provider = info.itemProviders(for: [.plainText]).first else { return false }
        let target = hit.group
        _ = provider.loadObject(ofClass: String.self) { text, _ in
            Task { @MainActor in
                if let text, let payload = CanvasDropPayload.parse(text) {
                    model.dropExternal(payload, onto: target, zone: zone)
                } else {
                    model.onDropRejected?()
                }
            }
        }
        return true
    }
}

struct CanvasExternalDropOverlay: View {
    @Environment(ThemeStore.self) private var theme
    let drop: ExternalDropModel

    var body: some View {
        let p = theme.palette
        ZStack(alignment: .topLeading) {
            if let hit = drop.hit {
                if let zone = hit.zone {
                    let r = CanvasDropGeometry.preview(hit.rect, zone: zone)
                    let ok = CanvasDropGeometry.fits(hit.rect, zone: zone)
                    let tint = ok ? p.accent : p.error
                    RoundedRectangle(cornerRadius: Radius.control)
                        .fill(tint.with(alpha: 0.14).color)
                        .overlay(RoundedRectangle(cornerRadius: Radius.control).strokeBorder(tint.color, style: StrokeStyle(lineWidth: 2, dash: zone == "center" ? [] : [6, 4])))
                        .frame(width: r.width, height: r.height)
                        .offset(x: r.minX, y: r.minY)
                        .kitID("ws", "drop-preview")
                }
                CompassTilesView(rect: hit.rect, zone: hit.zone, palette: p, center: "plus.rectangle.on.rectangle")
            }
        }
        .allowsHitTesting(false)
        .kitID("ws", "drop-overlay")
    }
}
