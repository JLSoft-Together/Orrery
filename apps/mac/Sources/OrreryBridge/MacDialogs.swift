import AppKit
import UniformTypeIdentifiers
@preconcurrency import OrreryFFI

public enum MacDialogs {
    @MainActor
    public static func confirm(_ req: ConfirmDto) -> UInt32? {
        if let v = DialogAnswers.shared.take([req.title, "confirm"]) {
            return DialogAnswers.confirmIndex(v, buttons: req.buttons, cancel: req.cancel)
        }
        let alert = NSAlert()
        alert.messageText = req.title
        alert.informativeText = req.detail
        alert.alertStyle = style(req.kind)
        for b in req.buttons { alert.addButton(withTitle: b) }
        if req.buttons.isEmpty { alert.addButton(withTitle: "OK") }
        let picked = alert.runModal().rawValue - NSApplication.ModalResponse.alertFirstButtonReturn.rawValue
        return index(picked, count: max(req.buttons.count, 1), cancel: req.cancel)
    }

    public static func index(_ picked: Int, count: Int, cancel: UInt32) -> UInt32 {
        guard picked >= 0, picked < count else { return cancel }
        return UInt32(picked)
    }

    public static func style(_ kind: DialogKindDto) -> NSAlert.Style {
        switch kind {
        case .info: .informational
        case .warning: .warning
        case .error: .critical
        }
    }

    @MainActor
    public static func pick(_ req: PickDto) -> [String]? {
        if let v = DialogAnswers.shared.take([req.title ?? "", "pick"]) { return DialogAnswers.pickPaths(v) }
        let panel = NSOpenPanel()
        panel.title = req.title ?? ""
        panel.canChooseDirectories = req.folder
        panel.canChooseFiles = !req.folder
        panel.allowsMultipleSelection = req.multiple
        panel.canCreateDirectories = req.createDirs
        if let start = req.start { panel.directoryURL = URL(fileURLWithPath: start) }
        let types = contentTypes(req.filters)
        if !types.isEmpty, !req.folder { panel.allowedContentTypes = types }
        guard panel.runModal() == .OK else { return nil }
        return panel.urls.map(\.path)
    }

    @MainActor
    public static func saveAs(_ req: SaveAsDto) -> String? {
        let panel = NSSavePanel()
        panel.title = req.title ?? ""
        if let start = req.start { panel.directoryURL = URL(fileURLWithPath: start) }
        if let name = req.name { panel.nameFieldStringValue = name }
        let types = contentTypes(req.filters)
        if !types.isEmpty { panel.allowedContentTypes = types }
        guard panel.runModal() == .OK else { return nil }
        return panel.url?.path
    }

    public static func contentTypes(_ filters: [FileFilterDto]) -> [UTType] {
        filters.flatMap(\.extensions).filter { $0 != "*" }.compactMap { UTType(filenameExtension: $0) }
    }

    public static func userDir(_ dir: UserDirDto) -> String? {
        let fm = FileManager.default
        let search: FileManager.SearchPathDirectory
        switch dir {
        case .home: return fm.homeDirectoryForCurrentUser.path
        case .download: search = .downloadsDirectory
        case .document: search = .documentDirectory
        case .picture: search = .picturesDirectory
        case .video: search = .moviesDirectory
        case .desktop: search = .desktopDirectory
        case .audio: search = .musicDirectory
        case .appData, .appLocalData, .config: search = .applicationSupportDirectory
        }
        return fm.urls(for: search, in: .userDomainMask).first?.path
    }
}
