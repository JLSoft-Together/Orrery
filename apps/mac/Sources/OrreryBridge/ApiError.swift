import Foundation

public enum AppError: Error, Equatable, Sendable {
    case denied
    case notFound
    case busy
    case cancelled
    case invalid
    case failed(String?)
    case unknown

    public init(code: String, detail: String?) {
        switch code {
        case "denied": self = .denied
        case "notFound": self = .notFound
        case "busy": self = .busy
        case "cancelled": self = .cancelled
        case "invalid": self = .invalid
        case "failed": self = .failed(detail)
        default: self = .unknown
        }
    }

    public init(channel error: ChannelError) {
        switch error {
        case .offline: self = .failed("offline")
        case .notPorted: self = .notFound
        case .failed(let text): self = AppError.parse(text)
        case .api(let e): self = e
        }
    }

    static let codes: Set<String> = ["denied", "notFound", "busy", "cancelled", "invalid", "failed", "unknown"]

    static func parse(_ text: String) -> AppError {
        if let json = JSONValue.parse(text), let code = json["code"]?.string, codes.contains(code) {
            return AppError(code: code, detail: json["detail"]?.string)
        }
        let head = text.split(separator: ":", maxSplits: 1, omittingEmptySubsequences: false)
        let token = head.first.map(String.init) ?? ""
        if codes.contains(token) {
            let detail = head.count > 1 ? head[1].trimmingCharacters(in: .whitespaces) : ""
            return AppError(code: token, detail: detail.isEmpty ? nil : detail)
        }
        return .failed(text.isEmpty ? nil : text)
    }

    public static func wrap(_ error: any Error) -> AppError {
        if let e = error as? AppError { return e }
        if error is CancellationError { return .cancelled }
        return .failed(String(describing: type(of: error)))
    }

    public var key: String {
        switch self {
        case .denied: "api.denied"
        case .notFound: "api.notFound"
        case .busy: "api.busy"
        case .cancelled: "api.cancelled"
        case .invalid: "api.invalid"
        case .failed: "api.failed"
        case .unknown: "api.unknown"
        }
    }
}
