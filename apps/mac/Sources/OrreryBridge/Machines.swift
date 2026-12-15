import Foundation
import Observation

public enum PeerRole: String, Sendable, Codable, CaseIterable {
    case view, chat, full

    public var canAnswer: Bool { self != .view }
    public var canOpenPane: Bool { self == .full }
}

public enum MachineLink: String, Sendable, Codable {
    case local, lan, relay
}

public enum MachineReach: String, Sendable, Codable {
    case online, stale, offline
}

public struct MachineInfo: Sendable, Equatable, Identifiable {
    public static let localId = "local"

    public var id: String
    public var name: String
    public var link: MachineLink
    public var reach: MachineReach
    public var role: PeerRole?
    public var lastSeen: String?

    public init(id: String, name: String, link: MachineLink, reach: MachineReach, role: PeerRole? = nil, lastSeen: String? = nil) {
        self.id = id
        self.name = name
        self.link = link
        self.reach = reach
        self.role = role
        self.lastSeen = lastSeen
    }

    public var isLocal: Bool { link == .local }
    public var canAnswer: Bool { isLocal || (reach == .online && (role?.canAnswer ?? false)) }
    public var canOpenPane: Bool { isLocal || (reach == .online && (role?.canOpenPane ?? false)) }
}

public enum QuestionKind: String, Sendable, Codable {
    case permission, question
}

public struct AnswerChoice: Sendable, Equatable, Identifiable {
    public var key: String
    public var label: String
    public var id: String { key }

    public init(key: String, label: String) {
        self.key = key
        self.label = label
    }
}

public struct PendingQuestion: Sendable, Equatable, Identifiable {
    public var id: String
    public var sessionId: String
    public var kind: QuestionKind
    public var prompt: String
    public var detail: String?
    public var choices: [AnswerChoice]

    public init(id: String, sessionId: String, kind: QuestionKind, prompt: String, detail: String? = nil, choices: [AnswerChoice]) {
        self.id = id
        self.sessionId = sessionId
        self.kind = kind
        self.prompt = prompt
        self.detail = detail
        self.choices = choices
    }
}

public struct PeerMachine: Sendable, Equatable, Identifiable {
    public var info: MachineInfo
    public var state: MonitorState
    public var questions: [String: PendingQuestion]
    public var id: String { info.id }

    public init(info: MachineInfo, state: MonitorState, questions: [String: PendingQuestion] = [:]) {
        self.info = info
        self.state = state
        self.questions = questions
    }
}

public enum AnswerOutcome: Sendable, Equatable {
    case sent, unavailable, refused
}

public protocol AnswerSink: Sendable {
    func answer(machine: String, session: String, key: String) async -> AnswerOutcome
}

public struct UnavailableAnswerSink: AnswerSink {
    public init() {}
    public func answer(machine: String, session: String, key: String) async -> AnswerOutcome { .unavailable }
}

public actor RecordingAnswerSink: AnswerSink {
    public private(set) var sent: [String] = []

    public init() {}

    public func answer(machine: String, session: String, key: String) async -> AnswerOutcome {
        sent.append("\(machine)/\(session)=\(key)")
        return .sent
    }
}

@MainActor
@Observable
public final class MachineHub {
    public private(set) var peers: [PeerMachine]
    public private(set) var localQuestions: [String: PendingQuestion]
    @ObservationIgnored public let localSink: any AnswerSink
    @ObservationIgnored public let peerSink: any AnswerSink

    public init(
        peers: [PeerMachine] = [], localQuestions: [String: PendingQuestion] = [:],
        localSink: any AnswerSink = UnavailableAnswerSink(), peerSink: any AnswerSink = UnavailableAnswerSink()
    ) {
        self.peers = peers
        self.localQuestions = localQuestions
        self.localSink = localSink
        self.peerSink = peerSink
    }

    public static func make(environment: [String: String] = ProcessInfo.processInfo.environment, localSink: (any AnswerSink)? = nil) -> MachineHub {
        let fixture = environment["ORRERY_SOURCE"] == "fixture"
        let peers = fixture || environment["ORRERY_PEERS"] == "fixture"
        return MachineHub(
            peers: peers ? SampleData.peers() : [],
            localQuestions: fixture ? SampleData.localQuestions() : [:],
            localSink: fixture ? RecordingAnswerSink() : (localSink ?? UnavailableAnswerSink()),
            peerSink: peers ? RecordingAnswerSink() : UnavailableAnswerSink()
        )
    }

    public func sink(for machine: String) -> any AnswerSink {
        machine == MachineInfo.localId ? localSink : peerSink
    }

    public func peer(_ id: String) -> PeerMachine? {
        peers.first { $0.id == id }
    }

    public func questions(machine: String) -> [String: PendingQuestion] {
        machine == MachineInfo.localId ? localQuestions : (peer(machine)?.questions ?? [:])
    }
}

public struct SessionRef: Sendable, Hashable {
    public var machine: String
    public var id: String

    public init(machine: String = MachineInfo.localId, id: String) {
        self.machine = machine
        self.id = id
    }

    public var isLocal: Bool { machine == MachineInfo.localId }
}
