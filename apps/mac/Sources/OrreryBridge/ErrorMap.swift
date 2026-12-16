import Foundation
@preconcurrency import OrreryFFI

public enum CoreBootError: Error, Equatable, Sendable {
    case portInUse
    case start(String)
    case config(String)
    case unavailable(String)

    init(_ error: any Error) {
        guard let e = error as? OrreryError else {
            self = .start(String(describing: type(of: error)))
            return
        }
        switch e {
        case .PortInUse: self = .portInUse
        case .Start(let reason): self = .start(reason)
        case .Config(let reason): self = .config(reason)
        case .Unavailable(let reason): self = .unavailable(reason)
        case .Api(let code, let detail): self = .unavailable(detail.map { "\(code): \($0)" } ?? code)
        }
    }
}
