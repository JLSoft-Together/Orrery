import Foundation
@preconcurrency import OrreryFFI

public struct EditorState: Sendable, Equatable {
    public var revision: UInt64 = 0
    public var saving = false
    public var failed = false
    public var dirty = false

    public init() {}
}

public final class EditorSession: Sendable {
    private let ffi = EditorSessionFfi()

    public init() {}

    public var state: EditorState {
        let s = ffi.state()
        var out = EditorState()
        out.revision = s.revision
        out.saving = s.saving != nil
        out.failed = s.failed
        out.dirty = s.dirty
        return out
    }

    public func edit(at now: Date = Date()) { _ = ffi.edit(nowMs: now.timeIntervalSince1970 * 1000) }
    public func beginSave() -> UInt64? { ffi.beginSave() }
    public func finishSave(_ revision: UInt64, ok: Bool) { ffi.finishSave(revision: revision, ok: ok) }
    public func markClean() { ffi.markClean() }
    public func clearFailed() { ffi.clearFailed() }
}

public enum EditorBlock: Sendable, Equatable {
    case large, lines, encoding, kind, unavailable
}

public enum EditorDiskChange: Sendable, Equatable {
    case ignore, reload, conflict
}

public struct EditorDiskView: Sendable, Equatable {
    public var kind: String
    public var text: String
    public var size: Double
    public var mtimeMs: Double
    public var invalidUtf8: Bool

    public init(kind: String, text: String, size: Double, mtimeMs: Double, invalidUtf8: Bool = false) {
        self.kind = kind
        self.text = text
        self.size = size
        self.mtimeMs = mtimeMs
        self.invalidUtf8 = invalidUtf8
    }

    public static func parse(_ v: JSONValue) -> EditorDiskView? {
        guard let kind = v["kind"]?.string else { return nil }
        return EditorDiskView(
            kind: kind, text: v["text"]?.string ?? "", size: v["size"]?.number ?? 0,
            mtimeMs: v["mtimeMs"]?.number ?? 0, invalidUtf8: v["invalidUtf8"]?.bool ?? false
        )
    }

    var dto: EditorViewDto { EditorViewDto(kind: kind, size: size, invalidUtf8: invalidUtf8, mtimeMs: mtimeMs) }
}

public enum EditorRules {
    public static func block(_ view: EditorDiskView?, canWrite: Bool = true) -> EditorBlock? {
        let lines = view.map { $0.text.utf8.reduce(1) { $1 == 10 ? $0 + 1 : $0 } } ?? 0
        return switch editorEditBlock(view: view?.dto, lineCount: UInt64(lines), canWrite: canWrite) {
        case .large: .large
        case .lines: .lines
        case .encoding: .encoding
        case .kind: .kind
        case .unavailable: .unavailable
        case nil: nil
        }
    }

    public static func diskChange(_ next: EditorDiskView, known: Double, dirty: Bool) -> EditorDiskChange {
        switch editorDiskChange(next: next.dto, knownMtime: known, dirty: dirty) {
        case .ignore: .ignore
        case .reload: .reload
        case .conflict: .conflict
        }
    }
}

private final class QuitAnswer: QuitAnswerCallback {
    private let deliver: @MainActor @Sendable (Bool) -> Void

    init(_ deliver: @escaping @MainActor @Sendable (Bool) -> Void) {
        self.deliver = deliver
    }

    func onAnswer(ok: Bool) {
        MainHop.post { [deliver] in deliver(ok) }
    }
}

public extension CoreHost {
    func confirmQuit(_ done: @escaping @MainActor @Sendable (Bool) -> Void) -> Bool {
        handle.confirmQuit(cb: QuitAnswer(done))
    }
}
