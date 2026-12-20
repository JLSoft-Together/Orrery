import Foundation
import Observation

@MainActor
@Observable
public final class RestorePickerModel {
    public private(set) var picker: RestorePicker
    public let unclean: Bool
    @ObservationIgnored public let layout: SavedLayout

    public init(layout: SavedLayout, gone: Set<String>, unclean: Bool) {
        self.layout = layout
        self.unclean = unclean
        picker = RestorePicker(projects: layout.restoreProjects, gone: gone)
    }

    public func toggle(_ key: String) { picker.toggle(key) }

    public func toggleAll() { picker.toggleAll() }

    public var result: SavedLayout { layout.filtered(picker.choice, gone: picker.gone) }
}
