import Foundation

public final class CmdHistTombstones: @unchecked Sendable {
    public static let key = "ccm.cmdhist.removed"
    public static let perProject = 400
    public static let projects = 40

    private let lock = NSLock()
    private let defaults: UserDefaults?
    private var memory: [String: [UInt64]]

    public init(defaults: UserDefaults? = nil) {
        self.defaults = defaults
        memory = Self.decode(defaults?.string(forKey: Self.key))
    }

    public func contains(_ project: String, _ at: UInt64) -> Bool {
        lock.lock()
        defer { lock.unlock() }
        return memory[project]?.contains(at) ?? false
    }

    public func all(_ project: String) -> Set<UInt64> {
        lock.lock()
        defer { lock.unlock() }
        return Set(memory[project] ?? [])
    }

    public func add(_ project: String, _ at: UInt64) {
        lock.lock()
        defer { lock.unlock() }
        var list = memory[project] ?? []
        guard !list.contains(at) else { return }
        list.append(at)
        memory[project] = Array(list.suffix(Self.perProject))
        if memory.count > Self.projects {
            for k in memory.keys.sorted().prefix(memory.count - Self.projects) where k != project { memory[k] = nil }
        }
        persist()
    }

    private func persist() {
        guard let defaults else { return }
        let strings = memory.mapValues { $0.map(String.init) }
        guard let data = try? JSONEncoder().encode(strings), let text = String(data: data, encoding: .utf8) else { return }
        defaults.set(text, forKey: Self.key)
    }

    static func decode(_ raw: String?) -> [String: [UInt64]] {
        guard let raw, let data = raw.data(using: .utf8), let dict = try? JSONDecoder().decode([String: [String]].self, from: data) else { return [:] }
        return dict.mapValues { $0.compactMap(UInt64.init) }
    }
}
