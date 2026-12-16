import SwiftUI

public struct KitColorPicker: View {
    @Environment(ThemeStore.self) private var theme
    @State private var hexText: String
    let label: String
    let id: String
    @Binding var color: HSVColor

    public init(_ label: String, id: String, color: Binding<HSVColor>) {
        self.label = label
        self.id = id
        self._color = color
        self._hexText = State(initialValue: color.wrappedValue.hex)
    }

    private func setPad(_ pt: CGPoint, in size: CGSize) {
        guard size.width > 0, size.height > 0 else { return }
        color.s = min(max(Double(pt.x / size.width), 0), 1)
        color.v = 1 - min(max(Double(pt.y / size.height), 0), 1)
        hexText = color.hex
    }

    public var body: some View {
        let p = theme.palette
        let hue = HSVColor(h: color.h, s: 1, v: 1).rgb
        VStack(alignment: .leading, spacing: Space.lg) {
            GeometryReader { geo in
                ZStack(alignment: .topLeading) {
                    LinearGradient(colors: [.white, Color(red: hue.r, green: hue.g, blue: hue.b)], startPoint: .leading, endPoint: .trailing)
                    LinearGradient(colors: [.clear, .black], startPoint: .top, endPoint: .bottom)
                    Circle()
                        .strokeBorder(.white, lineWidth: 2)
                        .background(Circle().strokeBorder(.black.opacity(0.4), lineWidth: 1))
                        .frame(width: Size.radio + 2, height: Size.radio + 2)
                        .offset(x: geo.size.width * color.s - (Size.radio + 2) / 2, y: geo.size.height * (1 - color.v) - (Size.radio + 2) / 2)
                }
                .clipShape(KitShape.control)
                .contentShape(Rectangle())
                .gesture(DragGesture(minimumDistance: 0).onChanged { setPad($0.location, in: geo.size) })
            }
            .frame(height: Size.colorPad)
            .accessibilityElement()
            .accessibilityLabel(L.s("color.pad"))
            .accessibilityValue(L.f("color.padValue", Int(color.s * 100), Int(color.v * 100)))
            .accessibilityAdjustableAction { dir in
                color.s = min(max(color.s + (dir == .increment ? 0.05 : -0.05), 0), 1)
                hexText = color.hex
            }
            .kitID("colorpicker", id, part: "pad")
            KitSlider(L.s("color.hue"), id: "\(id).h", value: Binding(get: { color.h }, set: { color.h = $0; hexText = color.hex }), range: 0...360)
            KitSlider(L.s("color.saturation"), id: "\(id).s", value: Binding(get: { color.s * 100 }, set: { color.s = $0 / 100; hexText = color.hex }), range: 0...100)
            KitSlider(L.s("color.brightness"), id: "\(id).v", value: Binding(get: { color.v * 100 }, set: { color.v = $0 / 100; hexText = color.hex }), range: 0...100)
            HStack(spacing: Space.md) {
                KitShape.tag.fill(color.hexColor).frame(width: Size.button, height: Size.button).overlay(KitShape.tag.strokeBorder(p.line2.color))
                    .accessibilityHidden(true)
                KitTextField(L.s("color.hex"), text: $hexText, onSubmit: commitHex)
                    .padding(.horizontal, Space.lg)
                    .frame(height: Size.button)
                    .elevation(.hairline, surface: .sunken, radius: Radius.control)
                    .kitID("colorpicker", id, part: "hex")
            }
        }
        .frame(width: Size.colorPickerWidth)
        .accessibilityElement(children: .contain)
        .accessibilityLabel(label)
        .kitID("colorpicker", id)
        .onChange(of: hexText) { _, t in
            if let c = HSVColor(hex: t), c.hex != color.hex { color = HSVColor(h: c.s == 0 ? color.h : c.h, s: c.s, v: c.v) }
        }
    }

    private func commitHex() {
        if let c = HSVColor(hex: hexText) { color = c }
        hexText = color.hex
    }
}

extension HSVColor {
    var hexColor: Color {
        let (r, g, b) = rgb
        return Color(red: r, green: g, blue: b)
    }
}
