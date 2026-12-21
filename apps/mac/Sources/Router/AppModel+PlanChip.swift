import Foundation
import OrreryBridge

extension AppModel {
    func openPlan(_ ref: SessionRef) {
        openSession(ref)
        PlanFocus.shared.ask(ref)
    }
}
