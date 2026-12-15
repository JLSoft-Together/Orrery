import Foundation
import Observation

public struct WorktreeEntry: Sendable, Equatable {
    public var path: String
    public var main: String
    public var branch: String?

    public init(path: String, main: String, branch: String?) {
        self.path = path
        self.main = main
        self.branch = branch
    }

    public var linked: Bool { path != main }
}

public struct WorktreeTable: Sendable, Equatable {
    public private(set) var entries: [String: WorktreeEntry] = [:]

    public init(_ entries: [WorktreeEntry] = []) {
        for e in entries { self.entries[e.path] = e }
    }

    public static func entries(from list: [GitWorktree]) -> [WorktreeEntry] {
        guard let main = list.first(where: { !$0.bare }) ?? list.first else { return [] }
        return list.filter { !$0.bare }.map { WorktreeEntry(path: $0.path, main: main.path, branch: $0.branch) }
    }

    public mutating func merge(_ list: [WorktreeEntry]) {
        guard let main = list.first?.main else { return }
        entries = entries.filter { $0.value.main != main }
        for e in list { entries[e.path] = e }
    }

    public func lookup(_ cwd: String) -> WorktreeEntry? {
        var path = cwd.count > 1 && cwd.hasSuffix("/") ? String(cwd.dropLast()) : cwd
        while !path.isEmpty {
            if let hit = entries[path] { return hit }
            guard let slash = path.lastIndex(of: "/"), slash != path.startIndex else { return nil }
            path = String(path[..<slash])
        }
        return nil
    }
}

@MainActor
@Observable
public final class WorktreeIndex {
    public static let refreshInterval: TimeInterval = 5

    public private(set) var table = WorktreeTable()
    @ObservationIgnored private let git: any GitSource
    @ObservationIgnored private var asked: Set<String> = []
    @ObservationIgnored private var inFlight: Set<String> = []
    @ObservationIgnored private var lastRefresh = Date.distantPast

    public init(git: any GitSource) {
        self.git = git
    }

    public func ensure(_ cwds: [String]) {
        let fresh = Set(cwds).filter { !$0.isEmpty && table.lookup($0) == nil && !asked.contains($0) }
        guard !fresh.isEmpty else { return }
        asked.formUnion(fresh)
        query(Array(fresh))
    }

    public func refreshAll(now: Date = Date()) {
        guard now.timeIntervalSince(lastRefresh) >= Self.refreshInterval else { return }
        lastRefresh = now
        let mains = Set(table.entries.values.map(\.main))
        asked.subtract(asked.filter { table.lookup($0) == nil })
        query(Array(mains))
    }

    public func waitIdle() async {
        while !inFlight.isEmpty { try? await Task.sleep(for: .milliseconds(20)) }
    }

    private func query(_ cwds: [String]) {
        for cwd in cwds where !inFlight.contains(cwd) {
            inFlight.insert(cwd)
            let git = self.git
            Task.detached(priority: .utility) { [weak self] in
                let list = (try? await git.worktrees(repo: cwd)) ?? []
                await self?.apply(cwd, WorktreeTable.entries(from: list))
            }
        }
    }

    private func apply(_ cwd: String, _ list: [WorktreeEntry]) {
        inFlight.remove(cwd)
        var next = table
        next.merge(list)
        if next != table { table = next }
    }
}
