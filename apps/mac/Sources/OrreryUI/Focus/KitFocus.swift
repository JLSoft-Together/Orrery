import SwiftUI

public extension View {
    func kitFocusable(_ on: Bool = true) -> some View {
        focusable(on, interactions: .activate)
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
