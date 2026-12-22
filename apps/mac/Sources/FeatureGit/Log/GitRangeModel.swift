import Foundation
import Observation
import OrreryBridge

public enum GitRangePhase: Sendable, Equatable {
    case idle, loading, noUpstream, failed
    case ready(GitRangeLists)
}

@MainActor
@Observable
public final class GitRangeModel {
    public var open = false
    public private(set) var phase: GitRangePhase = .idle
    @ObservationIgnored public var mask: @Sendable (String) -> String = { $0 }
    @ObservationIgnored let source: any GitRangeReading
    @ObservationIgnored private var seq = 0
    @ObservationIgnored private var root = ""

    public init(source: any GitRangeReading) {
        self.source = source
    }

    public func show(root: String) async {
        open = true
        self.root = root
        await load()
    }

    public func load() async {
        seq += 1
        let mine = seq
        phase = .loading
        let next: GitRangePhase
        do {
            next = try await source.ranges(repo: root).map { .ready($0) } ?? .noUpstream
        } catch {
            next = .failed
        }
        guard mine == seq else { return }
        phase = next
    }

    public func close() {
        seq += 1
        open = false
        phase = .idle
    }

    public func setRoot(_ next: String) {
        if open, next != root { close() }
    }
}
