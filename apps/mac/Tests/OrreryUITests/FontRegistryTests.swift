import AppKit
import XCTest
@testable import OrreryUI

final class FontRegistryTests: XCTestCase {
    static let sample = "Aa Ă Â Ê Ô Ơ Ư Đ ạ ả ấ ầ ẩ ẫ ậ"

    override func setUp() {
        FontRegistry.registerBundled()
    }

    func testManifestHasTwentyFamiliesWithAppGeist() {
        let all = FontRegistry.bundled
        XCTAssertEqual(all.count, 20)
        XCTAssertEqual(all.filter { $0.kind == .code }.count, 10)
        XCTAssertEqual(all.filter { $0.kind == .ui }.count, 10)
    }

    func testEveryFamilyRegistersWithCoreText() {
        for e in FontRegistry.bundled {
            XCTAssertTrue(FontRegistry.isInstalled(family: e.family), e.family)
            for f in e.files {
                let font = CTFontCreateWithName(f.postscript as CFString, 13, nil) as NSFont
                XCTAssertEqual(font.familyName, e.family, f.postscript)
            }
        }
    }

    func testVariableWeightAxisIsHonoured() throws {
        for e in FontRegistry.bundled where e.variable {
            let lo = e.weightRange.lowerBound
            let hi = e.weightRange.upperBound
            for w in [lo, hi, 500] {
                let font = try XCTUnwrap(FontRegistry.font(id: e.id, size: 14, weight: w), e.id)
                let got = try XCTUnwrap(FontRegistry.variationWeight(font), e.id)
                XCTAssertEqual(got, Double(e.clamp(w)), accuracy: 0.5, "\(e.id) \(w)")
            }
        }
    }

    func testStaticFamiliesPickNearestFile() throws {
        let plex = try XCTUnwrap(FontRegistry.entry("ibm-plex-mono"))
        XCTAssertFalse(plex.variable)
        XCTAssertEqual(plex.file(for: 700)?.postscript, "IBMPlexMono-SemiBold")
        let font = try XCTUnwrap(FontRegistry.font(id: "ibm-plex-mono", size: 13, weight: 500))
        XCTAssertEqual(font.fontName, "IBMPlexMono-Medium")
    }

    func testUiFamiliesRenderVietnamese() throws {
        for e in FontRegistry.bundled where e.kind == .ui {
            let font = try XCTUnwrap(FontRegistry.font(id: e.id, size: 14), e.id)
            XCTAssertTrue(FontRegistry.hasGlyphs(font, Self.sample), e.id)
        }
    }

    func testCodeFamiliesDeclareVietnameseHonestly() throws {
        for e in FontRegistry.bundled where e.kind == .code {
            let font = try XCTUnwrap(FontRegistry.font(id: e.id, size: 14), e.id)
            XCTAssertEqual(FontRegistry.hasGlyphs(font, Self.sample), e.vietnamese, e.id)
        }
    }

    func testCodeFontDefaultsToJetBrainsMono() {
        let f = FontRegistry.codeFont(size: 13)
        XCTAssertEqual(f.familyName, FontRegistry.codeFamily)
        XCTAssertEqual(FontRegistry.codeFont(size: 13, id: "inter").familyName, "Inter")
        XCTAssertEqual(FontRegistry.codeFont(size: 13, id: "missing").familyName, FontRegistry.codeFamily)
    }

    func testCssWeightMapping() {
        XCTAssertEqual(FontRegistry.cssWeight(.regular), 400)
        XCTAssertEqual(FontRegistry.cssWeight(.semibold), 600)
        XCTAssertEqual(FontRegistry.cssWeight(.bold), 700)
    }
}
