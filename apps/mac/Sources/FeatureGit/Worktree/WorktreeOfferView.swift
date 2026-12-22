import SwiftUI
import OrreryUI

struct WorktreeCommands: View {
    let commands: [String]

    var body: some View {
        VStack(alignment: .leading, spacing: Space.xxs) {
            ForEach(Array(commands.enumerated()), id: \.offset) { _, c in
                Text(verbatim: WorktreeScript.visible(c))
                    .font(TypeStyle.monoSmall.font)
                    .textSelection(.enabled)
                    .fixedSize(horizontal: false, vertical: true)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .padding(Space.lg)
        .kitSurface(.sunken)
    }
}

struct WorktreeSetupView: View {
    let model: WorktreeModel
    let offer: SetupOffer

    var body: some View {
        let free = model.busy == nil
        let runnable = WorktreeScript.runnable(offer.commands)
        Card(spacing: Space.sm) {
            KitText(L.f("m12.wt.setup.title", offer.branch), .bodyStrong, lines: 2)
            KitText(L.f("m12.wt.setup.body", offer.path), .small, tone: .secondary, lines: 4)
            WorktreeCommands(commands: offer.commands)
            if !runnable { InlineNote(L.s("m12.wt.cmd.hidden"), tone: .status(.error), icon: .error) }
            HStack(spacing: Space.sm) {
                if model.busy == .setup { Spinner("wt", size: .sm, tone: .secondary) }
                Spacer(minLength: 0)
                KitButton(L.s("m12.wt.setup.skip"), disabled: !free, id: "m12.wt.setup.skip") { model.skipSetup() }
                KitButton(L.s("m12.wt.setup.run"), icon: .run, variant: .primary, disabled: !free || !runnable || model.openTerminal == nil, id: "m12.wt.setup.run") { Task { await model.runSetup() } }
            }
        }
    }
}

struct WorktreeCleanupView: View {
    let model: WorktreeModel
    let offer: CleanupOffer

    var body: some View {
        let free = model.busy == nil
        let runnable = offer.withCommands.allSatisfy { WorktreeScript.runnable($0.commands) }
        Card(spacing: Space.sm) {
            KitText(L.s("m12.wt.cleanup.title"), .bodyStrong, lines: 2)
            KitText(L.s("m12.wt.cleanup.body"), .small, tone: .secondary, lines: 4)
            ForEach(offer.withCommands) { item in
                KitText(item.path, .monoSmall, tone: .tertiary, truncation: .middle).help(item.path)
                WorktreeCommands(commands: item.commands)
            }
            if !runnable { InlineNote(L.s("m12.wt.cmd.hidden"), tone: .status(.error), icon: .error) }
            HStack(spacing: Space.sm) {
                if !free { Spinner("wt", size: .sm, tone: .secondary) }
                Spacer(minLength: 0)
                KitButton(L.s("action.cancel"), disabled: !free, id: "m12.wt.cleanup.cancel") { model.cancelCleanup() }
                KitButton(L.s("m12.wt.cleanup.run"), icon: .trash, variant: .danger, disabled: !free || !runnable, id: "m12.wt.cleanup.run") { Task { await model.confirmCleanup() } }
            }
        }
    }
}
