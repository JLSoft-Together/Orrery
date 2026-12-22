import SwiftUI
import OrreryUI

struct WorktreeConfigView: View {
    let model: WorktreeModel

    var body: some View {
        switch model.config {
        case nil, .idle, .loading:
            ShimmerRows(count: 4)
        case .failed(let e):
            RemoteFailure(error: e, mask: model.mask) { Task { await model.loadConfig() } }
        case .ready(let c):
            content(c)
        }
    }

    @ViewBuilder private func content(_ c: WorktreeConfig) -> some View {
        let free = model.busy == nil
        if !c.exists {
            KitText(L.s("n2.wt.cfg.none"), .small, tone: .secondary, lines: 4)
            if !c.suggest.isEmpty { WorktreeCommands(commands: c.suggest) }
            HStack(spacing: Space.sm) {
                if model.busy == .config { Spinner("wt", size: .sm, tone: .secondary) }
                Spacer(minLength: 0)
                KitButton(L.s("n2.wt.cfg.create"), icon: .plus, variant: .primary, disabled: !free, id: "n2.wt.cfg.create") { Task { await model.suggestConfig() } }
            }
        } else {
            KitText(c.path, .monoSmall, tone: .tertiary, truncation: .middle).help(c.path)
            ForEach(c.errors, id: \.self) { e in
                InlineNote(model.mask(e), tone: .status(.error), icon: .error)
            }
            block(c, .setup, free)
            block(c, .cleanup, free)
            if c.setup.isEmpty, c.cleanup.isEmpty, c.errors.isEmpty { KitText(L.s("n2.wt.cfg.noCommands"), .small, tone: .tertiary) }
        }
    }

    @ViewBuilder private func block(_ c: WorktreeConfig, _ kind: WorktreeKind, _ free: Bool) -> some View {
        let commands = c.commands(kind)
        if !commands.isEmpty {
            let runnable = WorktreeScript.runnable(commands)
            HStack(spacing: Space.sm) {
                KitText(L.s(kind == .setup ? "n2.wt.cfg.setup" : "n2.wt.cfg.cleanup"), .bodyStrong)
                Spacer(minLength: 0)
                if c.pending(kind) {
                    RemoteStatusLabel(status: .waiting, text: L.s("n2.wt.cfg.pending"))
                } else {
                    RemoteStatusLabel(status: .done, text: L.s("n2.wt.cfg.approved"))
                }
            }
            WorktreeCommands(commands: commands)
            if !runnable { InlineNote(L.s("m12.wt.cmd.hidden"), tone: .status(.error), icon: .error) }
            if c.pending(kind) {
                HStack {
                    Spacer(minLength: 0)
                    KitButton(L.s("n2.wt.cfg.approve"), icon: .done, disabled: !free || !runnable, id: "n2.wt.cfg.approve.\(kind.rawValue)") { Task { await model.approveConfig(kind) } }
                }
            }
        }
    }
}
