import SwiftUI
import AppKit
import OrreryBridge
import OrreryUI

@MainActor
enum RailKeys {
    static let f2 = KeyEquivalent(Character(UnicodeScalar(NSF2FunctionKey)!))

    static func handle(_ press: KeyPress, model: RailModel, selected: SessionRef?, actions: RailActions) -> KeyPress.Result {
        let shift = press.modifiers.contains(.shift)
        let command = press.modifiers.contains(.command)
        switch press.key {
        case .escape:
            if model.filtering || !model.filterDraft.isEmpty { model.clearFilter(); return .handled }
            guard !model.selection.isEmpty else { return .ignored }
            model.clearSelection()
            return .handled
        case .upArrow:
            model.moveSelection(.by(-1), extend: shift, fallback: selected)
            return .handled
        case .downArrow:
            model.moveSelection(.by(1), extend: shift, fallback: selected)
            return .handled
        case .home:
            model.moveSelection(.first, extend: shift, fallback: selected)
            return .handled
        case .end:
            model.moveSelection(.last, extend: shift, fallback: selected)
            return .handled
        case .return:
            guard let ref = model.selection.cursor else { return .ignored }
            actions.openSession(ref)
            return .handled
        case Self.f2:
            guard let ref = model.selection.cursor ?? selected, ref.isLocal else { return .ignored }
            model.beginRename(ref)
            return .handled
        default:
            if command, press.characters.lowercased() == "f" {
                model.focusFilter()
                return .handled
            }
            if press.characters == "i", press.modifiers.isEmpty, let ref = model.selection.cursor {
                model.peekKeyboard(ref)
                return .handled
            }
            return .ignored
        }
    }
}
