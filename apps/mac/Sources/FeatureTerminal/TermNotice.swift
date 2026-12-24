import OrreryBridge

public enum TermNotice: Equatable, Sendable {
    case bookmarkAdded
    case bookmarkRemoved
    case bookmarkFull
    case linkCopied

    public var key: String {
        switch self {
        case .bookmarkAdded: return "term.bookmark.added"
        case .bookmarkRemoved: return "term.bookmark.removed"
        case .bookmarkFull: return "term.bookmark.full"
        case .linkCopied: return "term.link.copied"
        }
    }

    public var isBookmark: Bool { self != .linkCopied }

    static func of(_ r: HubBookmarkToggle) -> TermNotice {
        if r.removed != nil { return .bookmarkRemoved }
        return r.added != nil ? .bookmarkAdded : .bookmarkFull
    }
}
