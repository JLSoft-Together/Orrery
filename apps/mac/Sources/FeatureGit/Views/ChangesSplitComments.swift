import SwiftUI
import OrreryBridge
import OrreryUI

extension ChangesDiffPane {
    @ViewBuilder var splitComments: some View {
        let list = model.selected.map { model.comments.comments(for: $0) } ?? []
        if model.comments.selection != nil || !list.isEmpty {
            VStack(spacing: 0) {
                if model.comments.selection != nil { draft }
                if !list.isEmpty {
                    ScrollView {
                        VStack(alignment: .leading, spacing: Space.xs) {
                            ForEach(list) { c in CommentCard(comment: c) { model.comments.remove(c.id) } }
                        }
                        .padding(.horizontal, Space.md)
                        .padding(.vertical, Space.xs)
                    }
                    .frame(maxHeight: Size.splitComments)
                }
            }
            .hairline(.top)
            .kitID("diff", "split", part: "comments")
        }
    }
}
