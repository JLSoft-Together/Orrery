import SwiftUI
import OrreryBridge
import OrreryUI

struct PictureDiffView: View {
    let picture: ChangePicture

    var body: some View {
        if picture.loading {
            ShimmerRows(count: 6).padding(Space.xl).frame(maxHeight: .infinity, alignment: .top)
        } else if let old = picture.old.image, let new = picture.new.image {
            VStack(spacing: Space.sm) {
                KitText(L.f("git.m2b.image.sides", Self.size(old), Self.size(new)), .caption, tone: .tertiary)
                ImageCompare(before: old, after: new, id: "changes")
                    .id(picture.path)
            }
            .padding(Space.lg)
        } else {
            VStack(spacing: Space.md) {
                side(picture.old, title: L.s(picture.new == .absent ? "git.m2b.image.deleted" : "git.m2b.image.old"))
                side(picture.new, title: L.s(picture.old == .absent ? "git.m2b.image.added" : "git.m2b.image.new"))
                if picture.old == .absent && picture.new == .absent {
                    EmptyState(.file, title: L.s("git.m2b.image.none"), message: picture.path)
                }
            }
            .padding(Space.lg)
        }
    }

    @ViewBuilder private func side(_ side: PictureSide, title: String) -> some View {
        switch side {
        case .absent:
            EmptyView()
        case .shown(_, let image):
            VStack(spacing: Space.xs) {
                KitText(title + ", " + Self.size(image), .caption, tone: .tertiary)
                Image(nsImage: image).resizable().scaledToFit().accessibilityLabel(title)
            }
            .frame(maxHeight: .infinity)
        case .failed(let key):
            InlineNote(title + ": " + L.s(key), tone: .status(.waiting), icon: .info)
        }
    }

    static func size(_ image: NSImage) -> String {
        let rep = image.representations.first
        let w = rep.map { $0.pixelsWide > 0 ? $0.pixelsWide : Int(image.size.width) } ?? Int(image.size.width)
        let h = rep.map { $0.pixelsHigh > 0 ? $0.pixelsHigh : Int(image.size.height) } ?? Int(image.size.height)
        return "\(w) x \(h)"
    }
}
