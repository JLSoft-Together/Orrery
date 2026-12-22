import SwiftUI
import OrreryBridge
import OrreryUI

struct RemoteToolbar: View {
    let remote: RemoteModel

    var body: some View {
        if let report = remote.ci.value, report.state != .none {
            Button { Task { await remote.open(.pr) } } label: {
                Chip(L.s(report.state.key), icon: Icon.status(report.state.status), tone: .status(report.state.status), id: "git.log.ci")
            }
            .buttonStyle(.plain)
            .help(L.s("m3.ci.tip"))
        }
        KitButton(remote.current.map { L.f("m3.pr.chipN", $0.number) } ?? L.s("m3.pr.chip"), icon: .branch, variant: .ghost, disabled: remote.branch == nil, id: "git.log.pr") { Task { await remote.open(.pr) } }
        KitButton(L.s("m3.tab.issues"), icon: .info, variant: .ghost, disabled: remote.branch == nil, id: "git.log.issues") { Task { await remote.open(.issues) } }
    }
}
