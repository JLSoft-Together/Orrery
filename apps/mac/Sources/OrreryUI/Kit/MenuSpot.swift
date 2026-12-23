import AppKit
import SwiftUI

@MainActor
final class MenuSpot {
    weak var view: NSView?
}

final class MenuSpotView: NSView {
    override func hitTest(_ point: NSPoint) -> NSView? {
        nil
    }
}

struct MenuSpotReader: NSViewRepresentable {
    let spot: MenuSpot

    func makeNSView(context: Context) -> MenuSpotView {
        MenuSpotView()
    }

    func updateNSView(_ v: MenuSpotView, context: Context) {
        spot.view = v
    }
}
