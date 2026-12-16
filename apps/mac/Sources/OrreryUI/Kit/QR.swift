import SwiftUI
import OrreryBridge

public struct QrModel: Equatable, Sendable {
    public static let quiet = 2

    public let width: Int
    public let version: Int
    public let runs: [QrRunDto]
    public let rowsHex: [String]

    public init?(_ text: String) {
        guard let m = KitGeomBridge.qr(text) else { return nil }
        width = Int(m.width)
        version = Int(m.version)
        runs = m.runs
        rowsHex = m.rowsHex
    }

    public func side(module: CGFloat) -> CGFloat {
        CGFloat(KitGeomBridge.quietSize(width: width, module: Float(module), quiet: Self.quiet))
    }

    public var darkCount: Int { runs.reduce(0) { $0 + Int($1.len) } }
}

public struct KitQR: View {
    @Environment(ThemeStore.self) private var theme
    @Environment(\.shape) private var shape
    let model: QrModel?
    let text: String
    let name: String
    let label: String?
    let module: CGFloat
    let fixedContrast: Bool

    public init(_ text: String, name: String = "pair", label: String? = nil, module: CGFloat = Size.qrModule, fixedContrast: Bool = false) {
        self.text = text
        self.name = name
        self.label = label
        self.module = module
        self.fixedContrast = fixedContrast
        model = QrModel(text)
    }

    public var body: some View {
        if let model {
            VStack(spacing: Space.md) {
                code(model)
                if let label {
                    KitText(label, .caption, tone: .secondary).kitID("qr", name, part: "label")
                    KitText(text, .monoSmall, tone: .secondary)
                        .multilineTextAlignment(.center)
                        .frame(maxWidth: model.side(module: module))
                        .kitID("qr", name, part: "payload")
                }
            }
        } else {
            KitText(L.s("kit.qr.failed"), .small, tone: .tertiary).kitID("qr", name, part: "failed")
        }
    }

    private func code(_ m: QrModel) -> some View {
        let p = theme.palette
        let (dark, light) = fixedContrast ? (RGBA(0x000000), RGBA(0xFFFFFF)) : p.isDark ? (p.canvas, p.ink) : (p.ink, p.canvas)
        let side = m.side(module: module)
        let offset = module * CGFloat(QrModel.quiet)
        let module = module
        return Canvas { ctx, _ in
            ctx.fill(Path(CGRect(x: 0, y: 0, width: side, height: side)), with: .color(light.color))
            var path = Path()
            for r in m.runs {
                path.addRect(CGRect(x: offset + module * CGFloat(r.x), y: offset + module * CGFloat(r.y), width: module * CGFloat(r.len), height: module))
            }
            ctx.fill(path, with: .color(dark.color))
        }
        .frame(width: side, height: side)
        .clipShape(shape.card)
        .accessibilityElement()
        .accessibilityLabel(L.s("kit.qr.label"))
        .accessibilityAddTraits(.isImage)
        .kitID("qr", name)
    }
}
