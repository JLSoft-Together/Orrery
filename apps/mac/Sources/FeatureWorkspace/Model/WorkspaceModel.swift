import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class WorkspaceModel {
    public var layout = WorkspaceLayout()

    public init() {}

    public var focusedTab: PaneTab? { layout.focusedTab }
    public var focusedSessionId: String? { layout.focusedTab?.sessionId }
}

public struct PaneHeaderInfo: Equatable {
    public var machine: String
    public var project: String?
    public var branch: String?
    public var status: SessionStatus?

    public init(machine: String, project: String?, branch: String?, status: SessionStatus?) {
        self.machine = machine
        self.project = project
        self.branch = branch
        self.status = status
    }
}

public struct WorkspaceHooks {
    public var header: (PaneTab) -> PaneHeaderInfo
    public var tabStatus: (PaneTab) -> SessionStatus?
    public var newShell: () -> Void
    public var splitRight: () -> Void
    public var closeTab: (String) -> Void

    public init(
        header: @escaping (PaneTab) -> PaneHeaderInfo, tabStatus: @escaping (PaneTab) -> SessionStatus?,
        newShell: @escaping () -> Void, splitRight: @escaping () -> Void, closeTab: @escaping (String) -> Void
    ) {
        self.header = header
        self.tabStatus = tabStatus
        self.newShell = newShell
        self.splitRight = splitRight
        self.closeTab = closeTab
    }
}
