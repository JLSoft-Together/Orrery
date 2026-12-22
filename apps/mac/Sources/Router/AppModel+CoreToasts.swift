import Foundation
import Observation
import OrreryBridge

@Observable
@MainActor
public final class ToastCenter {
    public var rows: [CoreToast] = []
    @ObservationIgnored public var port: (any ToastPort)?
    @ObservationIgnored var task: Task<Void, Never>?
    @ObservationIgnored var inboxUndo: (toast: UUID, ids: [String])?

    public init() {}
}

extension AppModel {
    public func setCoreToasts(_ rows: [CoreToast]) {
        guard toasts.rows != rows else { return }
        toasts.rows = rows
    }

    public func closeCoreToast(_ id: String) {
        toasts.port?.dismiss(id)
        toasts.rows.removeAll { $0.id == id }
    }

    public func actCoreToast(_ id: String, _ action: String) {
        toasts.port?.act(id, action)
        if action == "break-off" { settings.prefs.setFlag("break", false) }
        closeCoreToast(id)
    }

    public func dismissTopCoreToast() {
        guard let first = toasts.rows.first else { return }
        closeCoreToast(first.id)
    }

    public func holdCoreToast(_ id: String, _ on: Bool) {
        toasts.port?.hold(id, on)
    }
}
