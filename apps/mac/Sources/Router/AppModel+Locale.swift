import Foundation
import OrreryBridge
import OrreryUI

extension AppModel {
    static let localeChannel = "ccm:locale"

    func pushLocale() {
        let code = HostL10n.localeCode
        let hub = channels
        Task { _ = await hub.call(Self.localeChannel, [.string(code)]) }
    }
}
