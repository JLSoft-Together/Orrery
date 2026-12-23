import AppKit
import XCTest
@testable import OrreryUI

@MainActor
enum DialogAudit {
    static let roles: Set<String> = ["AXButton", "AXCheckBox", "AXRadioButton", "AXPopUpButton", "AXMenuButton", "AXDisclosureTriangle", "AXTextField", "AXTextArea", "AXSlider", "AXSwitch"]

    struct Result {
        var stops: Int
        var missing: [String]
    }

    static func layers(in view: NSView) -> [DialogKeyView] {
        (view as? DialogKeyView).map { [$0] } ?? view.subviews.flatMap { layers(in: $0) }
    }

    static func inspect(_ host: NSView) -> [Result] {
        let found = layers(in: host)
        guard !found.isEmpty, let window = host.window else { return [] }
        _ = NSApplication.shared
        NSApp.accessibilitySetValue(true, forAttribute: NSAccessibility.Attribute(rawValue: "AXEnhancedUserInterface"))
        RunLoop.main.run(until: Date().addingTimeInterval(0.1))
        let all = found.flatMap { layer in
            layer.ring.stops().map { window.convertToScreen($0.convert($0.bounds, to: nil)).insetBy(dx: -4, dy: -4) }
        }
        return found.map { layer in
            let stops = all
            let own = layer.ring.stops().count
            let card = window.convertToScreen(layer.convert(layer.bounds, to: nil))
            var missing: [String] = []
            walk(host, card: card, stops: stops, into: &missing, depth: 0)
            return Result(stops: own, missing: missing)
        }
    }

    private static func walk(_ element: Any?, card: CGRect, stops: [CGRect], into missing: inout [String], depth: Int) {
        guard depth < 40, let e = element as? NSObject else { return }
        let role = text(e, "accessibilityRole")
        if roles.contains(role), e.responds(to: NSSelectorFromString("accessibilityFrame")), let frame = (e.value(forKey: "accessibilityFrame") as? NSValue)?.rectValue {
            let enabled = e.responds(to: NSSelectorFromString("isAccessibilityEnabled")) ? (e.value(forKey: "accessibilityEnabled") as? Bool) != false : true
            let center = CGPoint(x: frame.midX, y: frame.midY)
            if enabled, frame.width > 0, frame.height > 0, card.contains(center), !stops.contains(where: { $0.contains(center) || frame.insetBy(dx: -4, dy: -4).contains(CGPoint(x: $0.midX, y: $0.midY)) }) {
                missing.append("\(role):\(text(e, "accessibilityLabel"))")
            }
        }
        for child in (e.responds(to: NSSelectorFromString("accessibilityChildren")) ? e.value(forKey: "accessibilityChildren") as? [Any] : nil) ?? [] {
            walk(child, card: card, stops: stops, into: &missing, depth: depth + 1)
        }
    }

    private static func text(_ e: NSObject, _ key: String) -> String {
        guard e.responds(to: NSSelectorFromString(key)) else { return "" }
        return e.value(forKey: key) as? String ?? ""
    }
}
