import Foundation

extension AppModel {
    func retryUsage() {
        lastContexts.usage = ""
        refreshUsage()
        pushCoreContexts()
    }
}
