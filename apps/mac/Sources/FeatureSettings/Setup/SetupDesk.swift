import Foundation
import Observation
import OrreryBridge

public struct SetupNote: Sendable, Equatable {
    public var key: String
    public var ok: Bool
    public var arg: String?
    public var detail: String?

    public init(_ key: String, ok: Bool = false, arg: String? = nil, detail: String? = nil) {
        self.key = key
        self.ok = ok
        self.arg = arg
        self.detail = detail
    }
}

public enum SetupText {
    public static let mask = "•••"
    public static let detailMax = 160

    public static func clean(_ text: String, secret: String? = nil) -> String {
        let s = (secret ?? "").trimmingCharacters(in: .whitespacesAndNewlines)
        let scrubbed = s.count >= 4 ? text.replacingOccurrences(of: s, with: mask) : text
        return String(ShareMask.text(scrubbed).prefix(detailMax))
    }

    public static func failure(_ v: JSONValue) -> String? {
        guard v["ok"]?.bool == false else { return nil }
        return [v["error"]?.string, v["code"]?.string].compactMap { $0 }.first { !$0.isEmpty } ?? "failed"
    }

    public static func clock(_ seconds: Int) -> String {
        let s = max(0, seconds)
        return String(format: "%d:%02d", s / 60, s % 60)
    }

    public static func take(_ text: inout String) -> String? {
        let t = text.trimmingCharacters(in: .whitespacesAndNewlines)
        text = ""
        return t.isEmpty ? nil : t
    }
}

@MainActor
@Observable
public final class SetupDesk {
    @ObservationIgnored public var hub: ChannelHub?
    @ObservationIgnored var late: ((String) -> Void)?
    @ObservationIgnored private let describe: (String) -> SetupNote?
    public private(set) var busy: [String] = []
    public private(set) var note: SetupNote?
    private(set) var epoch = 0
    @ObservationIgnored private var waiting: [CheckedContinuation<Void, Never>] = []

    init(describe: @escaping (String) -> SetupNote?) {
        self.describe = describe
    }

    public var idle: Bool { busy.isEmpty }

    func say(_ next: SetupNote?) {
        note = next
    }

    func reset() {
        epoch += 1
        busy = []
        note = nil
        wake()
    }

    func whenIdle() async {
        guard !idle else { return }
        await withCheckedContinuation { waiting.append($0) }
    }

    private func wake() {
        guard idle else { return }
        let next = waiting
        waiting = []
        for one in next { one.resume() }
    }

    func run(_ channel: String, _ args: [JSONValue], secret: String? = nil, force: Bool = false, falseFails: Bool = false, keep: Set<String> = [], explain: ((String) -> SetupNote?)? = nil) async -> JSONValue? {
        guard force || idle else { return nil }
        let mine = epoch
        busy.append(channel)
        note = nil
        let reply = await hub?.call(channel, args) ?? .failure(.offline)
        guard mine == epoch else {
            if case .success = reply { late?(channel) }
            return nil
        }
        if let i = busy.firstIndex(of: channel) { busy.remove(at: i) }
        wake()
        switch reply {
        case .failure(let e):
            note = SetupNote(e.key, detail: SetupText.clean(e.detail, secret: secret))
            return nil
        case .success(let v):
            guard let code = SetupText.failure(v) ?? (falseFails && v.bool == false ? "failed" : nil), !keep.contains(code) else { return v }
            if var n = explain.map({ $0(code) }) ?? describe(code) {
                n.detail = v["detail"]?.string.map { SetupText.clean($0, secret: secret) }
                note = n
            }
            return nil
        }
    }
}
