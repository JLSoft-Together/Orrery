import Foundation

extension NewSessionModel {
    public var devUrlValue: URL? { devUrl.flatMap(LaunchWebURL.normalize) }

    public func isPinned(_ path: String) -> Bool { pinnedPaths.contains(path) }

    public func togglePin(_ path: String) {
        pinnedPaths = LaunchRecent.togglePin(pinnedPaths, path: path)
        defaults.set(pinnedPaths, forKey: LaunchRecent.pinnedKey)
    }

    public func toggleUrlField() {
        urlField.toggle()
        if urlField { urlDraft = devUrl ?? "" }
    }

    public func submitUrl() -> LaunchQuickAction? {
        guard let url = LaunchWebURL.normalize(urlDraft) else {
            urlInvalid = true
            return nil
        }
        urlInvalid = false
        urlField = false
        devUrl = url.absoluteString
        defaults.set(url.absoluteString, forKey: LaunchWebURL.devKey)
        return .open(url)
    }
}
