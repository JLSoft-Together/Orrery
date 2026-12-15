import Foundation
import Observation

public enum PlanPhase: Sendable, Equatable {
    case loading
    case ready
}

@MainActor
@Observable
public final class PlanBoardModel {
    public let root: String
    public private(set) var files: [PlanFile] = []
    public private(set) var phase: PlanPhase = .loading
    public private(set) var error: PlanError?
    public private(set) var folded: Set<String> = []
    public private(set) var busy: Set<String> = []
    @ObservationIgnored private var generation = 0

    public init(root: String) {
        self.root = root
    }

    public var totals: (done: Int, total: Int) {
        files.reduce((0, 0)) { ($0.0 + $1.done, $0.1 + $1.total) }
    }

    public func busyKey(_ file: PlanFile, _ item: PlanItem) -> String { "\(file.path):\(item.line)" }

    public func isFolded(_ file: PlanFile) -> Bool { folded.contains(file.path) }

    public func toggleFold(_ file: PlanFile) {
        if folded.contains(file.path) { folded.remove(file.path) } else { folded.insert(file.path) }
    }

    public func reload() async {
        generation += 1
        let mine = generation
        phase = .loading
        error = nil
        let dir = root
        let found = await Task.detached(priority: .userInitiated) { PlanScan.scan(root: dir) }.value
        guard mine == generation else { return }
        files = found
        phase = .ready
    }

    public func toggle(_ file: PlanFile, _ item: PlanItem) async {
        let key = busyKey(file, item)
        guard !busy.contains(key) else { return }
        busy.insert(key)
        error = nil
        let result = await Task.detached(priority: .userInitiated) { PlanScan.writeToggle(file, item: item) }.value
        busy.remove(key)
        switch result {
        case .success(let fresh):
            if let i = files.firstIndex(where: { $0.path == fresh.path }) { files[i] = fresh }
            files = PlanParse.sorted(files)
        case .failure(let e):
            error = e
        }
    }

    public func clearError() { error = nil }
}
