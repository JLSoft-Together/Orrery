import SwiftUI
import OrreryBridge
import OrreryUI

public struct AdoptBanner: View {
    let flow: AdoptFlow
    let name: String
    let cancel: () -> Void

    public init(flow: AdoptFlow, name: String, cancel: @escaping () -> Void) {
        self.flow = flow
        self.name = name
        self.cancel = cancel
    }

    public var body: some View {
        let status: SessionStatus = flow.stage == "asking" ? .waiting : .working
        Banner(Icon.status(status), title: AdoptCopy.banner(flow, name: name), tone: .status(status)) {
            if flow.canCancel {
                KitButton(L.s("adopt.cancel"), variant: .ghost, id: "adopt-cancel-\(flow.flow)", action: cancel)
            }
        }
        .wrappingTitle()
    }
}
