import SwiftUI

struct KitMenuPopover: ViewModifier {
    @Binding var open: Bool
    let entries: () -> [MenuEntry]

    func body(content: Content) -> some View {
        content.popover(isPresented: $open, arrowEdge: .bottom) {
            KitMenuCard(entries: entries()) { entry in
                open = false
                entry.run()
            }
        }
    }
}

extension View {
    public func kitMenuPopover(isPresented: Binding<Bool>, entries: @autoclosure @escaping () -> [MenuEntry]) -> some View {
        modifier(KitMenuPopover(open: isPresented, entries: entries))
    }
}
