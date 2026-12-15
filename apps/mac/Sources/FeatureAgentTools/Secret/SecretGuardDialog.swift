import SwiftUI
import OrreryUI

public struct SecretGuardDialog: View {
    @State private var hits: [SecretHit]
    let unstage: (String) -> Void
    let cancel: () -> Void
    let proceed: () -> Void

    public init(hits: [SecretHit], unstage: @escaping (String) -> Void, cancel: @escaping () -> Void, proceed: @escaping () -> Void) {
        _hits = State(initialValue: hits)
        self.unstage = unstage
        self.cancel = cancel
        self.proceed = proceed
    }

    public var body: some View {
        let groups = SecretScan.group(hits)
        DialogCard(.secret, title: L.s("tools.secret.title"), dismiss: cancel) {
            if groups.isEmpty {
                InlineNote(L.s("tools.secret.none"), tone: .accent, icon: .checkOn)
            } else {
                InlineNote(L.f("tools.secret.summary", hits.count, groups.count), tone: .status(.error), icon: .secret)
                ScrollView(.vertical) {
                    LazyVStack(alignment: .leading, spacing: Space.xl) {
                        ForEach(groups) { g in fileBlock(g) }
                    }
                }
                .frame(maxHeight: Size.queueList)
            }
        } footer: {
            KitText(L.s("tools.secret.hint"), .caption, tone: .tertiary, lines: 2)
            Spacer(minLength: 0)
            KitButton(L.s("action.cancel"), variant: .primary, key: .confirm, action: cancel)
            KitButton(L.s("tools.secret.proceed"), variant: .danger, action: proceed)
        }
    }

    private func fileBlock(_ g: SecretFileGroup) -> some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            HStack(spacing: Space.md) {
                KitIcon(.file, size: .md, tone: .secondary)
                KitText(g.path, .bodyStrong, truncation: .middle).frame(maxWidth: .infinity, alignment: .leading)
                KitButton(L.s("tools.secret.unstage"), icon: .minus) {
                    unstage(g.path)
                    hits = SecretScan.without(hits, path: g.path)
                }
            }
            ForEach(g.kinds, id: \.kind) { k in
                HStack(alignment: .top, spacing: Space.md) {
                    Chip(L.s(k.kind.key), icon: .secret, tone: .status(.error))
                    KitText(k.hits.map { "L\($0.line) \($0.masked)" }.joined(separator: ", "), .monoSmall, tone: .tertiary, lines: 2)
                }
                .padding(.leading, Space.x3)
            }
        }
    }
}
