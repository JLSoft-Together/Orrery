import XCTest
import SwiftUI
import AppKit
import SnapshotTesting
import OrreryBridge
@testable import OrreryUI

@MainActor
final class MotionSnapshotTests: XCTestCase {
    override func setUp() async throws {
        FontRegistry.registerBundled()
        L.language = .en
    }

    func host<V: View>(_ theme: ThemeId, motion: MotionMode, size: CGSize, @ViewBuilder _ content: () -> V) -> NSView {
        let store = ThemeStore(defaults: UserDefaults(suiteName: "snap-\(UUID().uuidString)")!, override: theme.rawValue, osReducedMotion: false)
        store.motionPref = motion
        let root = content()
            .frame(width: size.width, height: size.height, alignment: .topLeading)
            .kitSurface(.canvas)
            .environment(store)
            .environment(\.displayScale, 2)
            .environment(\.colorScheme, store.palette.isDark ? .dark : .light)
        let view = NSHostingView(rootView: root)
        view.appearance = NSAppearance(named: store.palette.isDark ? .darkAqua : .aqua)
        view.frame = CGRect(origin: .zero, size: size)
        view.layoutSubtreeIfNeeded()
        return view
    }

    func testSpinnerRestingForReducedAndOff() {
        for mode in [MotionMode.reduced, .off] {
            let view = host(.orreryDark, motion: mode, size: CGSize(width: 160, height: 40)) {
                Spinner("snap").padding(Space.xl)
            }
            assertSnapshot(of: view, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: mode.rawValue)
        }
    }

    func testGalaxyBackdropStaticSky() {
        let view = host(.galaxy, motion: .off, size: CGSize(width: 480, height: 300)) {
            Color.clear.background { SkyBackdrop() }
        }
        assertSnapshot(of: view, as: .image(precision: 0.99, perceptualPrecision: 0.98), named: "galaxy")
    }
}
