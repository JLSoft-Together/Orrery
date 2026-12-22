import Foundation
import OrreryBridge

extension FilesModel {
    public var hasText: Bool { edit != nil || viewer == .text }

    var textSnapshot: (@Sendable () -> String)? {
        if let edit {
            let text = edit.editor.text
            return { text }
        }
        guard viewer == .text else { return nil }
        let shown = lines
        return { shown.map(\.text).joined(separator: "\n") }
    }

    func renderKind(_ path: String) -> RenderKind? {
        desk == nil ? nil : RenderRules.kind(path)
    }

    func isFlutterSource(_ path: String) -> Bool {
        desk != nil && path.hasSuffix(".dart") && RenderRules.inside(path, root: root)
    }

    var wantsFlutter: Bool {
        preview && openPath.map(isFlutterSource) == true
    }

    func flutterModel(_ hub: ChannelHub) -> FlutterPreviewModel {
        if let flutter { return flutter }
        let made = FlutterPreviewModel(hub: hub)
        flutter = made
        return made
    }

    var renderStamp: String { "\(outlineStamp)|\(textRevision)" }

    public var outlineStamp: String {
        "\(openPath ?? "")|\(edit?.state.revision ?? 0)|\(edit == nil ? lines.count : -1)|\(viewer == .text)"
    }

    public func refreshOutline() async {
        outlineToken += 1
        let mine = outlineToken
        guard let path = openPath, let text = textSnapshot else {
            outline = nil
            outlinePath = nil
            return
        }
        if outlinePath != path { outline = nil }
        outlinePath = path
        let found = await Task.detached(priority: .userInitiated) { CodeOutline.items(path: path, text: text()) ?? [] }.value
        guard mine == outlineToken, path == openPath else { return }
        outline = found
    }

    public func jump(path: String, line: Int) async {
        jumpToken += 1
        let mine = jumpToken
        closeHistory()
        if openPath != path || viewer != .text { await open(path) }
        guard mine == jumpToken else { return }
        query = ""
        focusLine = nil
        reveal(path: path, line: line)
    }

    public func open(match: FindMatch) async {
        await jump(path: (root as NSString).appendingPathComponent(match.path), line: match.line)
    }

    public var wordAtCaret: String? {
        guard let edit else { return nil }
        return CodeOutline.word(in: edit.editor.text, at: edit.editor.caret)
    }

    public func goto(definition: Bool) async {
        guard let word = wordAtCaret ?? (edit == nil ? SelectedText.word(selectedText()) : nil) else {
            gotoNote = edit == nil ? "m8.goto.selectWord" : "m8.goto.noWord"
            return
        }
        gotoNote = nil
        await lookUp(word, definition: definition)
    }

    public func lookUp(_ word: String, definition: Bool) async {
        navTab = .search
        await finder.lookUp(word: word, definition: definition)
    }

    public func show(_ tab: NavTab) async {
        guard tab != navTab else { return }
        finder.cancel()
        navTab = tab
        switch tab {
        case .todo: await finder.scanTodos()
        case .search: if finder.todo { finder.clear() }
        case .tree, .outline: break
        }
    }
}

extension FilesModel {
    public func dismissGotoNote() { gotoNote = nil }
}
