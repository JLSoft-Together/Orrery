import Foundation
@preconcurrency import OrreryFFI

public struct TerminalProblem: Sendable, Equatable {
    public var file: String
    public var line: Int
    public var col: Int
    public var message: String
    public var severity: String
}

public enum TerminalProblems {
    public static func scan(_ lines: [String], cwd: String) -> [TerminalProblem] {
        terminalProblems(lines: lines, cwd: cwd).map {
            TerminalProblem(file: $0.file, line: Int(clamping: $0.line), col: Int(clamping: $0.col), message: $0.message, severity: $0.severity)
        }
    }
}
