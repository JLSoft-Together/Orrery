import OrreryUI

extension FilesModel {
    public func reveal(path: String, line: Int) {
        guard openPath == path, line >= 1 else { return }
        if let edit {
            edit.editor.seek(line: line - 1)
        } else if viewer == .text, line <= lines.count {
            focusLine = line - 1
        }
    }

    var focusMark: Range<Int>? {
        guard let i = focusLine, lines.indices.contains(i) else { return nil }
        return 0..<lines[i].text.count
    }
}
