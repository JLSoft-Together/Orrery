import SwiftUI

public extension View {
    func kitFocusable(_ on: Bool = true, press: (() -> Void)? = nil) -> some View {
        modifier(DialogFocusable(on: on, outline: nil as RoundedRectangle?, press: press))
    }

    func kitFocusable<S: Shape>(_ on: Bool = true, outline: S, press: @escaping () -> Void) -> some View {
        modifier(DialogFocusable(on: on, outline: outline, press: press))
    }
}

@MainActor
public enum A11yAnnounce {
    public static var sink: (String) -> Void = { text in
        AccessibilityNotification.Announcement(text).post()
    }

    public static func post(_ parts: String?...) {
        let text = parts.compactMap { $0 }.filter { !$0.isEmpty }.joined(separator: ". ")
        if !text.isEmpty { sink(text) }
    }
}
