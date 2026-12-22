import Foundation
import OrreryBridge

struct HeaderChip: Equatable, Identifiable {
    let status: SessionStatus
    let key: String
    let count: Int
    var id: String { key }
}

struct HeaderWorst: Equatable {
    let provider: Provider
    let left: Int
    let status: SessionStatus
    let stale: Bool
}

enum HeaderChips {
    static func counts(_ h: CoreHeader?) -> [HeaderChip] {
        guard let h else { return [] }
        return [
            HeaderChip(status: .waiting, key: "status.hdr.needs", count: h.needs),
            HeaderChip(status: .working, key: "status.hdr.running", count: h.running),
            HeaderChip(status: .idle, key: "status.hdr.idle", count: h.idle),
        ].filter { $0.count > 0 }
    }

    static func worst(_ h: CoreHeader?) -> HeaderWorst? {
        guard let h, let name = h.worstProvider, let left = h.worstLeft else { return nil }
        let provider = Provider(rawValue: name) ?? .unknown
        let status: SessionStatus = switch h.worstLevel {
        case "critical": .error
        case "warn": .waiting
        default: .done
        }
        return HeaderWorst(provider: provider, left: left, status: status, stale: h.worstStale)
    }
}
