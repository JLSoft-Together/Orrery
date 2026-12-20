import SwiftUI

struct KitMenuPopover: ViewModifier {
    @Binding var open: Bool
    let entries: () -> [MenuEntry]

    func body(content: Content) -> some View {
        content.popover(isPresented: $open, arrowEdge: .bottom) {
            KitMenuCard(entries: entries(), dismiss: { open = false }) { entry in
                open = false
                KitMenuDeferred.run(entry.run)
            }
        }
    }
}

enum KitMenuDeferred {
    static func run(_ action: @escaping () -> Void) {
        DispatchQueue.main.async(execute: action)
    }
}

extension View {
    public func kitMenuPopover(isPresented: Binding<Bool>, entries: @autoclosure @escaping () -> [MenuEntry]) -> some View {
        modifier(KitMenuPopover(open: isPresented, entries: entries))
    }
}
