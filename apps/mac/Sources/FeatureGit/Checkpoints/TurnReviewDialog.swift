import SwiftUI
import OrreryBridge
import OrreryUI

public struct TurnReviewDialog: View {
    let model: CheckpointModel
    let name: String
    let openChanges: () -> Void
    let dismiss: () -> Void

    public init(model: CheckpointModel, name: String, openChanges: @escaping () -> Void, dismiss: @escaping () -> Void) {
        self.model = model
        self.name = name
        self.openChanges = openChanges
        self.dismiss = dismiss
    }

    public var body: some View {
        CheckpointCard(model: model, title: L.f("m14.turn.title", name), id: "turnReview", openChanges: openChanges, dismiss: dismiss)
    }
}
