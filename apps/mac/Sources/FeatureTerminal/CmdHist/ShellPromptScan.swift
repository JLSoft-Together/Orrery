import Foundation
import os

public struct ShellPromptScan: Sendable, Equatable {
    static let markLength = 7

    public private(set) var integrated = false
    public private(set) var atPrompt = false
    private var tail: [UInt8] = []

    public init() {}

    public mutating func reset() {
        self = ShellPromptScan()
    }

    public mutating func feed(_ chunk: ArraySlice<UInt8>) {
        guard !chunk.isEmpty else { return }
        let all = tail.isEmpty ? Array(chunk) : tail + chunk
        tail = []
        let n = all.count
        var i = 0
        while i + 1 < n {
            if all[i] == 0x1b, all[i + 1] == 0x5d {
                if i + Self.markLength > n {
                    tail = Array(all[i...])
                    return
                }
                apply(all, at: i + 2)
            }
            i += 1
        }
        if all.last == 0x1b { tail = [0x1b] }
    }

    private mutating func apply(_ b: [UInt8], at s: Int) {
        let code = (b[s], b[s + 1], b[s + 2], b[s + 3])
        let known = code == (0x36, 0x33, 0x33, 0x3b) || code == (0x31, 0x33, 0x33, 0x3b)
        guard known else { return }
        switch b[s + 4] {
        case 0x41, 0x42:
            integrated = true
            atPrompt = true
        case 0x43:
            integrated = true
            atPrompt = false
        case 0x44:
            integrated = true
        default:
            break
        }
    }
}

final class PromptTracker: Sendable {
    private let state = OSAllocatedUnfairLock(initialState: ShellPromptScan())

    var current: ShellPromptScan { state.withLock { $0 } }

    func feed(_ bytes: ArraySlice<UInt8>) {
        state.withLock { $0.feed(bytes) }
    }
}

public struct CommandFacts: Sendable, Equatable {
    public var shell: Bool
    public var live: Bool
    public var normalBuffer: Bool
    public var running: Bool
    public var integrated: Bool
    public var atPrompt: Bool

    public init(shell: Bool, live: Bool, normalBuffer: Bool, running: Bool, integrated: Bool, atPrompt: Bool) {
        self.shell = shell
        self.live = live
        self.normalBuffer = normalBuffer
        self.running = running
        self.integrated = integrated
        self.atPrompt = atPrompt
    }
}

public enum CommandGate {
    public enum Block: Sendable, Equatable { case notShell, unavailable, busy, noIntegration }

    public static func run(_ f: CommandFacts) -> Block? {
        guard f.shell else { return .notShell }
        guard f.live else { return .unavailable }
        guard f.normalBuffer, !f.running else { return .busy }
        guard f.integrated else { return .noIntegration }
        guard f.atPrompt else { return .busy }
        return nil
    }

    public static func insert(_ f: CommandFacts) -> Block? {
        guard f.shell else { return .notShell }
        guard f.live else { return .unavailable }
        guard f.normalBuffer, !f.running else { return .busy }
        if f.integrated, !f.atPrompt { return .busy }
        return nil
    }
}
