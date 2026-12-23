import Foundation
import Observation
import OrreryBridge
import OrreryUI

public enum AnswerState: Sendable, Equatable {
    case sending(String)
    case sent(String)
    case unavailable
    case refused
}

public struct InboxFilter: Sendable, Equatable, Identifiable {
    public var id: String
    public var name: String
    public var count: Int
}

public struct InboxSectionRows: Sendable, Equatable, Identifiable {
    public var section: InboxSection
    public var groups: [InboxGroup]
    public var id: String { section.rawValue }
    public var count: Int { groups.reduce(0) { $0 + $1.cards.count } }
}

@MainActor
@Observable
public final class InboxModel {
    public var machineFilter: String?
    public private(set) var groups: [InboxGroup] = []
    public private(set) var dismissed: Set<String> = []
    public private(set) var answers: [String: AnswerState] = [:]

    public private(set) var selectedId: String?
    public var drafts: [String: String] = [:]
    public var external: Set<String> = []
    @ObservationIgnored public var textSender: (@MainActor (SessionRef, String) async -> Bool)?
    @ObservationIgnored private var lastInputs: [InboxMachineInput] = []
    @ObservationIgnored private var dismissedSeen: [String: Date] = [:]

    public static let dismissedGrace: TimeInterval = 600

    public init() {}

    public var cardIds: [String] { shown.flatMap(\.cards).map(\.id) }

    public var selectedCard: InboxCard? { selectedId.flatMap { card($0) } }

    public func select(_ id: String?) {
        selectedId = id
    }

    public func move(_ delta: Int) {
        let ids = cardIds
        guard !ids.isEmpty else { return }
        guard let current = selectedId.flatMap(ids.firstIndex(of:)) else {
            selectedId = delta >= 0 ? ids.first : ids.last
            return
        }
        selectedId = ids[min(max(current + delta, 0), ids.count - 1)]
    }

    public func nextAnswerable(after id: String?) -> InboxCard? {
        let cards = groups.flatMap(\.cards).filter { $0.kind == .permission || $0.kind == .question }
        guard !cards.isEmpty else { return nil }
        guard let id, let i = cards.firstIndex(where: { $0.id == id }) else { return cards.first }
        return cards[(i + 1) % cards.count]
    }

    public func restore(_ cardId: String) {
        guard dismissed.remove(cardId) != nil else { return }
        update(lastInputs)
        if card(cardId) != nil { select(cardId) }
    }

    public func update(_ inputs: [InboxMachineInput], now: Date = Date()) {
        lastInputs = inputs
        pruneDismissed(inputs, now: now)
        let next = InboxBuilder.build(inputs, dismissed: dismissed, now: now)
        if next != groups { groups = next }
        if let s = selectedId, !cardIds.contains(s) { selectedId = nil }
        let live = Set(next.flatMap(\.cards).compactMap(\.questionId))
        for key in answers.keys where !live.contains(key) { answers[key] = nil }
        if !drafts.isEmpty {
            let cards = Set(next.flatMap(\.cards).map(\.id))
            let kept = drafts.filter { cards.contains($0.key) }
            if kept.count != drafts.count { drafts = kept }
        }
    }

    func pruneDismissed(_ inputs: [InboxMachineInput], now: Date) {
        guard !dismissed.isEmpty else {
            if !dismissedSeen.isEmpty { dismissedSeen = [:] }
            return
        }
        let live = InboxBuilder.liveIds(inputs, now: now)
        var keep = dismissed
        for id in dismissed {
            if live.contains(id) {
                dismissedSeen[id] = now
            } else if now.timeIntervalSince(dismissedSeen[id] ?? now) >= Self.dismissedGrace {
                keep.remove(id)
            } else if dismissedSeen[id] == nil {
                dismissedSeen[id] = now
            }
        }
        if keep != dismissed { dismissed = keep }
        dismissedSeen = dismissedSeen.filter { keep.contains($0.key) }
    }

    public var shown: [InboxGroup] {
        guard let f = machineFilter else { return groups }
        return groups.filter { $0.machine.id == f }
    }

    public var sections: [InboxSectionRows] {
        InboxSection.allCases.compactMap { s in
            let rows = shown.filter { $0.cards.first?.section == s }
            return rows.isEmpty ? nil : InboxSectionRows(section: s, groups: rows)
        }
    }

    public var waitingCount: Int {
        groups.flatMap(\.cards).filter { $0.status == .waiting }.count
    }

    public var total: Int { groups.reduce(0) { $0 + $1.cards.count } }

    public var filters: [InboxFilter] {
        var order: [String] = []
        var names: [String: String] = [:]
        var counts: [String: Int] = [:]
        for g in groups {
            if names[g.machine.id] == nil {
                order.append(g.machine.id)
                names[g.machine.id] = g.machine.name
            }
            counts[g.machine.id, default: 0] += g.cards.count
        }
        return order.map { InboxFilter(id: $0, name: names[$0] ?? $0, count: counts[$0] ?? 0) }
    }

    public func dismiss(_ cardId: String, now: Date = Date()) {
        dismissedSeen[cardId] = now
        if selectedId == cardId {
            let ids = cardIds
            let i = ids.firstIndex(of: cardId) ?? 0
            selectedId = ids.indices.contains(i + 1) ? ids[i + 1] : (i > 0 ? ids[i - 1] : nil)
        }
        dismissed.insert(cardId)
        groups = groups.compactMap { g in
            var g = g
            g.cards.removeAll { $0.id == cardId }
            return g.cards.isEmpty ? nil : g
        }
    }

    public func card(_ id: String) -> InboxCard? {
        groups.lazy.flatMap(\.cards).first { $0.id == id }
    }

    public func canSend(_ card: InboxCard) -> Bool {
        guard card.canAnswer, let qid = card.questionId else { return false }
        switch answers[qid] {
        case .sending, .sent: return false
        default: return true
        }
    }

    @discardableResult
    public func answer(cardId: String, choice: AnswerChoice, sink: any AnswerSink) async -> AnswerState? {
        guard let card = card(cardId), canSend(card), let qid = card.questionId, card.choices.contains(choice) else { return nil }
        answers[qid] = .sending(choice.label)
        let outcome = await sink.answer(machine: card.session.machine, session: card.session.id, key: choice.key)
        let state: AnswerState = switch outcome {
        case .sent: .sent(choice.label)
        case .unavailable: .unavailable
        case .refused: .refused
        }
        if answers[qid] != nil { answers[qid] = state }
        return state
    }

    public func canSendText(_ cardId: String) -> Bool {
        guard textSender != nil, let card = card(cardId), card.takesText, canSend(card) else { return false }
        return !(drafts[cardId] ?? "").trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    @discardableResult
    public func sendDraft(_ cardId: String) async -> AnswerState? {
        guard canSendText(cardId), let card = card(cardId), let qid = card.questionId, let sender = textSender else { return nil }
        let text = (drafts[cardId] ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        answers[qid] = .sending(L.s("inbox.reply.label"))
        let state: AnswerState = await sender(card.session, text) ? .sent(L.s("inbox.reply.label")) : .refused
        if answers[qid] != nil { answers[qid] = state }
        if case .sent = state { drafts[cardId] = nil }
        return state
    }
}
