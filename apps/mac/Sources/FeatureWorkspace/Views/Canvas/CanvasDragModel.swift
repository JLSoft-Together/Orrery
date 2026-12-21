import AppKit
import CoreGraphics
import Observation
import OrreryBridge

enum CanvasSpace {
    static let name = "ws.canvas"
}

struct PaneDragHandle {
    var update: (CGPoint, CGPoint) -> Void
    var end: () -> Void
}

@MainActor
@Observable
final class CanvasDragModel {
    private(set) var state: WsDragState?
    private(set) var sourceId: String?
    private(set) var title = ""
    private(set) var pointer: CGPoint = .zero
    var size: CGSize = .zero
    let spring = TabSpringDriver()
    @ObservationIgnored var tabFrames: TabFrameBook?
    @ObservationIgnored private let session = WsDrag()
    @ObservationIgnored private var started = false
    @ObservationIgnored private var cancelled = false
    @ObservationIgnored private var monitor: Any?

    var dragging: Bool { state?.dragging ?? false }

    func update(group: String, title: String, rects: [String: CGRect], start: CGPoint, at point: CGPoint) {
        guard !cancelled else { return }
        if !started {
            session.setGeom(canvas: size, panes: rects.map { (key: $0.key, rect: $0.value) })
            guard session.down(start, kind: .pane, key: group) else { return }
            started = true
            sourceId = group
            self.title = title
        }
        let next = session.moved(point, swap: NSEvent.modifierFlags.contains(.command))
        pointer = point
        if next.dragging {
            state = next
            installMonitor()
            spring.hover(tabFrames.flatMap { TabSpring.target(at: point, frames: $0.frames, excluding: group) })
        } else {
            spring.cancel()
        }
    }

    func finish() -> WsDrop? {
        let drop = started && !cancelled ? session.up() : nil
        reset()
        return drop
    }

    private func reset() {
        spring.cancel()
        if started { session.cancel() }
        started = false
        cancelled = false
        state = nil
        sourceId = nil
        removeMonitor()
    }

    private func abort() {
        spring.cancel()
        session.escape()
        cancelled = true
        state = nil
        sourceId = nil
        removeMonitor()
    }

    private func installMonitor() {
        guard monitor == nil else { return }
        monitor = NSEvent.addLocalMonitorForEvents(matching: [.keyDown, .flagsChanged]) { [weak self] event in
            guard let self else { return event }
            if event.type == .keyDown, event.keyCode == 53 {
                self.abort()
                return nil
            }
            if event.type == .flagsChanged, self.started, !self.cancelled {
                self.state = self.session.swapChanged(event.modifierFlags.contains(.command))
            }
            return event
        }
    }

    private func removeMonitor() {
        if let monitor { NSEvent.removeMonitor(monitor) }
        monitor = nil
    }
}
