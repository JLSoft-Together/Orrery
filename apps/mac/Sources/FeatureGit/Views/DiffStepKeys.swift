import SwiftUI

enum DiffStepKey {
    static let f7 = KeyEquivalent(Character(UnicodeScalar(0xF70A)!))
}

struct DiffStepShortcuts: View {
    let model: ChangesModel

    var body: some View {
        ZStack {
            Button("") { model.stepBlock(1) }.keyboardShortcut(DiffStepKey.f7, modifiers: [])
            Button("") { model.stepBlock(-1) }.keyboardShortcut(DiffStepKey.f7, modifiers: .shift)
        }
        .opacity(0)
        .frame(width: 0, height: 0)
        .allowsHitTesting(false)
        .accessibilityHidden(true)
    }
}
