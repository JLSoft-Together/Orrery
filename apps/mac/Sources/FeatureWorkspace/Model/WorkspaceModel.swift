import Foundation
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class WorkspaceModel {
    public var layout = WorkspaceLayout()

    public init() {}

    public var focusedTab: PaneTab? { layout.focusedTab }
    public var focusedSession: SessionRef? { layout.focusedTab?.session }
}

extension PaneTab {
    public var icon: Icon {
        switch source {
        case .session, .shell: .terminal
        case .changes: .diff
        case .files: .folder
        }
    }
}

public struct PaneHeaderInfo: Equatable {
    public var machine: String
    public var project: String?
    public var branch: String?
    public var status: SessionStatus?
    public var changes: Int?

    public init(machine: String, project: String?, branch: String?, status: SessionStatus?, changes: Int? = nil) {
        self.machine = machine
        self.project = project
        self.branch = branch
        self.status = status
        self.changes = changes
    }
}

public struct WorkspaceHooks {
    public var header: (PaneTab) -> PaneHeaderInfo
    public var tabStatus: (PaneTab) -> SessionStatus?
    public var newShell: () -> Void
    public var splitRight: () -> Void
    public var closeTab: (String) -> Void
    public var openTool: (PaneSource, PaneTab) -> Void

    public init(
        header: @escaping (PaneTab) -> PaneHeaderInfo, tabStatus: @escaping (PaneTab) -> SessionStatus?,
        newShell: @escaping () -> Void, splitRight: @escaping () -> Void, closeTab: @escaping (String) -> Void,
        openTool: @escaping (PaneSource, PaneTab) -> Void = { _, _ in }
    ) {
        self.openTool = openTool
        self.header = header
        self.tabStatus = tabStatus
        self.newShell = newShell
        self.splitRight = splitRight
        self.closeTab = closeTab
    }
}
