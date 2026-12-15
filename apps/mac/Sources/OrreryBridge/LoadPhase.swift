import Foundation

public enum LoadPhase: Sendable, Equatable {
    case loading, ready, empty, failed(LoadFailure)
}

public enum LoadFailure: String, Sendable, Equatable {
    case notRepository, unavailable, failed, notFound, denied

    public init(_ error: any Error) {
        switch error {
        case GitError.notRepository: self = .notRepository
        case GitError.unavailable: self = .unavailable
        case FileError.notFound: self = .notFound
        case FileError.denied: self = .denied
        case FileError.unavailable: self = .unavailable
        default: self = .failed
        }
    }

    public var messageKey: String { "load.failed.\(rawValue)" }
}
