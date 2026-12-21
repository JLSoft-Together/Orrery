import SwiftUI
import FeatureRun

extension AppModel {
    func wireDevicesPanel() {
        let model = devices
        settings.devicesPanel = { AnyView(DevicesPanel(model: model, embedded: true)) }
        model.onConnectPhone = { [weak self] in self?.openSettings("remote") }
        model.onTool = { [weak self] tool, row in
            guard let self, self.overlay == nil, let session = self.devices.makeToolSession(tool, row) else { return }
            self.overlay = .deviceTool(session)
        }
    }
}
