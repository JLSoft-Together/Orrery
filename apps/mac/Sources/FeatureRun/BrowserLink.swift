import AppKit
import Foundation
import OrreryBridge

public enum BrowserLink {
    public static let maxLength = WebURL.maxLength

    public static func url(_ raw: String) -> URL? { WebURL.normalize(raw) }

    @MainActor
    public static func open(_ raw: String, opener: (URL) -> Bool = { NSWorkspace.shared.open($0) }) -> OpenResult {
        guard let u = url(raw) else { return .invalid }
        return opener(u) ? .opened(u) : .failed
    }

    public enum OpenResult: Equatable {
        case opened(URL)
        case invalid
        case failed
    }
}
