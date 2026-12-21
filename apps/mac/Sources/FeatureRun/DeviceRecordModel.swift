import AppKit
import Foundation
import Observation
import OrreryBridge

public struct RecordClip: Equatable {
    public var token: String
    public var bytes: Double
    public var durationMs: Double
    public var frames: Int
    public var framesFailed: Int
    public var preview: Data?
    public var savedName: String?
}

public enum RecordPhase: Equatable {
    case idle, starting
    case recording(startedAt: Date, limitMs: Double)
    case stopping
    case stopped(RecordClip)
    case failed(String)
}

@MainActor
@Observable
public final class DeviceRecordModel {
    let id: String
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored private var gen = 0
    public private(set) var phase: RecordPhase = .idle
    public private(set) var note: String?
    public private(set) var working = false

    public init(id: String, hub: ChannelHub) {
        self.id = id
        self.hub = hub
    }

    public var isRecording: Bool {
        switch phase {
        case .starting, .recording, .stopping: true
        default: false
        }
    }

    public func start() async {
        guard !isRecording else { return }
        if case .stopped(let clip) = phase { _ = await hub.call("ccm:dev-rec-discard", [.string(clip.token)]) }
        gen += 1
        let g = gen
        note = nil
        phase = .starting
        let r = DeviceToolCall.outcome(await hub.call("ccm:dev-rec-start", [.string(id)]))
        guard g == gen else { return }
        switch r {
        case .failure(let f): phase = .failed(f.text)
        case .success(let v):
            let started = v.optNum("startedAt").map { Date(timeIntervalSince1970: $0 / 1000) } ?? Date()
            phase = .recording(startedAt: started, limitMs: v.num("limitMs"))
        }
    }

    public func stop() async {
        guard case .recording = phase else { return }
        gen += 1
        let g = gen
        phase = .stopping
        let r = DeviceToolCall.outcome(await hub.call("ccm:dev-rec-stop", [.string(id)]))
        guard g == gen else { return }
        switch r {
        case .failure(let f): phase = .failed(f.text)
        case .success(let v): phase = .stopped(Self.clip(v))
        }
    }

    public func cancel() async {
        guard isRecording else { return }
        gen += 1
        phase = .idle
        _ = await hub.call("ccm:dev-rec-cancel", [.string(id)])
    }

    public func save(device: String) async {
        guard case .stopped(var clip) = phase, !working else { return }
        working = true
        note = nil
        let base = Self.baseName(device)
        let raw = await hub.call("ccm:dev-rec-save", [.string(clip.token), .string(base)])
        working = false
        if DeviceToolText.isCancelled(raw) { return }
        switch DeviceToolCall.outcome(raw) {
        case .failure(let f): note = f.text
        case .success(let v):
            clip.savedName = v.text("name")
            phase = .stopped(clip)
        }
    }

    public func discard() async {
        guard case .stopped(let clip) = phase else { return }
        phase = .idle
        note = nil
        _ = await hub.call("ccm:dev-rec-discard", [.string(clip.token)])
    }

    public func end() async {
        if isRecording { await cancel() }
        if case .stopped = phase { await discard() }
    }

    static func clip(_ v: JSONValue) -> RecordClip {
        let frames = v.strings("frames")
        let mid = frames.isEmpty ? nil : frames[frames.count / 2]
        return RecordClip(
            token: v.text("token"), bytes: v.num("bytes"), durationMs: v.num("durationMs"), frames: frames.count,
            framesFailed: ToolInt.count(v.num("framesFailed")), preview: mid.flatMap(Self.imageData)
        )
    }

    static func imageData(_ url: String) -> Data? {
        guard let comma = url.firstIndex(of: ",") else { return nil }
        return Data(base64Encoded: String(url[url.index(after: comma)...]))
    }

    static func baseName(_ device: String) -> String {
        let safe = device.map { $0.isASCII && ($0.isLetter || $0.isNumber || $0 == "." || $0 == "-") ? $0 : "-" }
        let s = String(safe).trimmingCharacters(in: CharacterSet(charactersIn: "-."))
        return s.isEmpty ? "screen" : "screen-" + String(s.prefix(40))
    }

    static func duration(_ ms: Double) -> String {
        let total = max(0, Int((ms / 1000).rounded()))
        return String(format: "%d:%02d", total / 60, total % 60)
    }
}
