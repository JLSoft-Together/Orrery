import OrreryUI

extension GitLogRefsModel {
    func blockedByUnsaved() -> Bool {
        guard log?.unsaved?(root) == true else { return false }
        notice = GitNote(text: L.s("git.m2.unsaved"), error: true)
        return true
    }
}
