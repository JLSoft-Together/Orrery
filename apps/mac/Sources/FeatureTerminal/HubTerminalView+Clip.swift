import AppKit
import SwiftTerm
import OrreryBridge

enum TermClip {
    static func paths(_ urls: [URL]) -> String? {
        let text = DropPaths.text(DropPaths.extract(urls))
        return text.isEmpty ? nil : text + " "
    }

    static func linkText(_ target: TermLinkTarget) -> String {
        switch target {
        case .url(let url): return url
        case .file(let path, _, _): return path
        }
    }
}

extension HubTerminalView {
    var agentInside: Bool {
        guard isShell, isLive, let shellPid, let hasAgent else { return false }
        return hasAgent(shellPid)
    }

    func asksAgent(_ event: NSEvent) -> Bool {
        let k = TermKeyInput(event)
        if k.keyCode == TermKeys.returnKey || k.keyCode == TermKeys.keypadEnter { return TermKeys.newlineMods.contains(k.mods) }
        return k.keyCode == TermKeys.keyV && k.mods == .command
    }

    func pasteSpecial(_ board: NSPasteboard) -> Bool {
        let urls = board.readObjects(forClasses: [NSURL.self], options: [.urlReadingFileURLsOnly: true]) as? [URL] ?? []
        if let text = TermClip.paths(urls) {
            pasteText(text)
            if !isShell || agentInside { onAgentPaste?() }
            return true
        }
        guard TermKeys.hasImage(board.types ?? []), !isShell || agentInside else { return false }
        send(source: self, data: TermKeys.agentImagePaste[...])
        onAgentPaste?()
        return true
    }

    func copyLink(window point: NSPoint, to board: NSPasteboard) -> Bool {
        guard let hit = linkHit(window: point) else { return false }
        board.clearContents()
        guard board.setString(TermClip.linkText(hit.link.target), forType: .string) else { return false }
        onNotice?(.linkCopied)
        return true
    }
}
