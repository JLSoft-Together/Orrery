import Foundation
import Observation

public enum PlanStepStatus: String, Sendable, Equatable {
    case done, active, pending

    public init(raw: String) {
        self = PlanStepStatus(rawValue: raw) ?? .pending
    }
}

public enum PlanSource: String, Sendable, Equatable {
    case desktop, todo, task

    public init(raw: String) {
        self = PlanSource(rawValue: raw) ?? .desktop
    }
}

public struct PlanStepDTO: Sendable, Equatable {
    public var text: String
    public var status: String

    public init(text: String, status: String) {
        self.text = text
        self.status = status
    }
}

public struct PlanCardDTO: Sendable, Equatable {
    public var items: [PlanStepDTO]
    public var done: UInt32
    public var total: UInt32
    public var source: String
    public var recap: String?
    public var subagentsRunning: UInt32

    public init(items: [PlanStepDTO], done: UInt32, total: UInt32, source: String, recap: String? = nil, subagentsRunning: UInt32 = 0) {
        self.items = items
        self.done = done
        self.total = total
        self.source = source
        self.recap = recap
        self.subagentsRunning = subagentsRunning
    }
}

public struct PlanStep: Sendable, Equatable, Identifiable {
    public var index: Int
    public var text: String
    public var status: PlanStepStatus
    public var id: Int { index }
}

public struct PlanProgress: Sendable, Equatable {
    public var done: Int
    public var total: Int
    public var stale: Bool

    public init(done: Int, total: Int, stale: Bool = false) {
        self.total = max(total, 0)
        self.done = min(max(done, 0), self.total)
        self.stale = stale
    }

    public var isComplete: Bool { total > 0 && done >= total }
    public var fraction: Double { total > 0 ? Double(done) / Double(total) : 0 }
    public var label: String { "\(done)/\(total)" }
}

public struct PlanCardModel: Sendable, Equatable, Identifiable {
    public static let maxSteps = 30
    public static let maxStepChars = 160
    public static let maxRecapChars = 300

    public var id: String
    public var steps: [PlanStep]
    public var progress: PlanProgress
    public var source: PlanSource
    public var recap: String?
    public var subagentsRunning: Int

    public var stale: Bool { progress.stale }
    public var isComplete: Bool { progress.isComplete }

    public var activeIndex: Int? { steps.first { $0.status == .active }?.index }

    public func subagentsLine(at index: Int) -> Int? {
        guard !stale, subagentsRunning > 0, index == activeIndex else { return nil }
        return subagentsRunning
    }

    public static func from(_ dto: PlanCardDTO, id: String, stale: Bool = false) -> PlanCardModel? {
        let steps = dto.items.prefix(maxSteps).enumerated().map { i, s in
            PlanStep(index: i, text: String(s.text.trimmingCharacters(in: .whitespacesAndNewlines).prefix(maxStepChars)), status: PlanStepStatus(raw: s.status))
        }
        guard !steps.isEmpty else { return nil }
        let total = dto.total > 0 ? Int(dto.total) : steps.count
        let recap = dto.recap.map { String($0.trimmingCharacters(in: .whitespacesAndNewlines).prefix(maxRecapChars)) }.flatMap { $0.isEmpty ? nil : $0 }
        return PlanCardModel(
            id: id, steps: steps, progress: PlanProgress(done: Int(dto.done), total: total, stale: stale),
            source: PlanSource(raw: dto.source), recap: recap, subagentsRunning: Int(dto.subagentsRunning)
        )
    }

    public func markedStale(_ value: Bool) -> PlanCardModel {
        var copy = self
        copy.progress.stale = value
        return copy
    }
}

public enum ChangedFileStatus: String, Sendable, Equatable {
    case added = "A", modified = "M", deleted = "D"

    public init(raw: String) {
        self = ChangedFileStatus(rawValue: raw.uppercased()) ?? .modified
    }
}

public struct ChangedFileDTO: Sendable, Equatable {
    public var path: String
    public var status: String
    public var added: UInt32
    public var removed: UInt32

    public init(path: String, status: String, added: UInt32, removed: UInt32) {
        self.path = path
        self.status = status
        self.added = added
        self.removed = removed
    }
}

public struct ChangedFile: Sendable, Equatable, Identifiable {
    public var path: String
    public var status: ChangedFileStatus
    public var added: Int
    public var removed: Int
    public var id: String { path }

    public var name: String { path.split(separator: "/").last.map(String.init) ?? path }
    public var dir: String {
        guard let i = path.lastIndex(of: "/") else { return "" }
        return String(path[...i])
    }
}

public struct ChangedFilesModel: Sendable, Equatable, Identifiable {
    public static let collapsedCount = 3

    public var id: String
    public var files: [ChangedFile]
    public var approx: Bool

    public var count: Int { files.count }
    public var added: Int { files.reduce(0) { $0 + $1.added } }
    public var removed: Int { files.reduce(0) { $0 + $1.removed } }
    public var hiddenCount: Int { max(count - Self.collapsedCount, 0) }

    public func visible(expanded: Bool) -> [ChangedFile] {
        expanded ? files : Array(files.prefix(Self.collapsedCount))
    }

    public static func from(_ dtos: [ChangedFileDTO], id: String, approx: Bool = true) -> ChangedFilesModel? {
        var seen = Set<String>()
        let files = dtos.compactMap { d -> ChangedFile? in
            guard !d.path.isEmpty, seen.insert(d.path).inserted else { return nil }
            return ChangedFile(path: d.path, status: ChangedFileStatus(raw: d.status), added: Int(d.added), removed: Int(d.removed))
        }
        return files.isEmpty ? nil : ChangedFilesModel(id: id, files: files, approx: approx)
    }
}

public struct PlanFocusRequest: Sendable, Equatable {
    public var session: SessionRef
    public var serial: Int
}

@MainActor
@Observable
public final class PlanFocus {
    public static let shared = PlanFocus()

    public private(set) var request: PlanFocusRequest?
    @ObservationIgnored private var serial = 0

    public init() {}

    public func ask(_ session: SessionRef) {
        serial += 1
        request = PlanFocusRequest(session: session, serial: serial)
    }

    public func consume(for session: SessionRef) -> PlanFocusRequest? {
        guard let r = request, r.session == session else { return nil }
        request = nil
        return r
    }
}

public struct ScrollRequest<ID: Hashable>: Equatable {
    public var id: ID
    public var serial: Int

    public init(id: ID, serial: Int) {
        self.id = id
        self.serial = serial
    }
}
