import Foundation

extension TerminalRegistry {
    public enum CommandRun: Sendable, Equatable {
        case ran, notShell, busy, noIntegration, multiline, unavailable

        init(_ block: CommandGate.Block) {
            switch block {
            case .notShell: self = .notShell
            case .unavailable: self = .unavailable
            case .busy: self = .busy
            case .noIntegration: self = .noIntegration
            }
        }
    }

    public func runCommand(_ text: String, tabId: String) -> CommandRun {
        guard let v = views[tabId] as? HubTerminalView else { return .unavailable }
        guard CmdHistRules.runnable(text) != nil else {
            return text.contains(where: \.isNewline) ? .multiline : .unavailable
        }
        return v.runLine(text)
    }

    public func isShellPane(_ tabId: String) -> Bool {
        (views[tabId] as? HubTerminalView).map { $0.isShell && $0.isLive } ?? false
    }

    public func isShellRunning(_ tabId: String) -> Bool {
        (views[tabId] as? HubTerminalView)?.marks.running != nil
    }

    public func freqModel(for tabId: String, make: () -> FreqCommandsModel) -> FreqCommandsModel {
        if let m = freqModels[tabId] { return m }
        let m = make()
        freqModels[tabId] = m
        return m
    }

    public func existingFreqModel(_ tabId: String) -> FreqCommandsModel? { freqModels[tabId] }
}
