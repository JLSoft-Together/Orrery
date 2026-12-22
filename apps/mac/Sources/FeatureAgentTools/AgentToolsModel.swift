import Foundation
import Observation
import OrreryBridge

public enum AgentTab: String, Sendable, CaseIterable {
    case notes, context, perm, extensions, session, handoff, attach
}

@MainActor
@Observable
public final class AgentToolsModel {
    public var tab = AgentTab.notes
    @ObservationIgnored public var resumeHandoff: (@MainActor (_ root: String, _ name: String) -> Void)?
    @ObservationIgnored public var fill: HandoffFill?
    public private(set) var root = ""
    public private(set) var session: String?
    public private(set) var others: [Checkout] = []
    public private(set) var notes: ProjectNotesModel
    public private(set) var context: ContextModel
    public private(set) var perm: PermModel
    public private(set) var extensions: ExtensionsModel
    public private(set) var tools: SessionToolsModel
    public private(set) var handoff: HandoffModel
    public private(set) var attach: AttachModel
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var drafts: [String: ProjectNotesModel] = [:]

    public init(hub: ChannelHub) {
        self.hub = hub
        notes = ProjectNotesModel(root: "", hub: hub)
        context = ContextModel(root: "", hub: hub)
        perm = PermModel(root: "", hub: hub)
        extensions = ExtensionsModel(root: "", hub: hub)
        tools = SessionToolsModel(root: "", session: nil, hub: hub)
        handoff = HandoffModel(root: "", hub: hub)
        attach = AttachModel(hub: hub)
    }

    public func point(root next: String, session nextSession: String?, others nextOthers: [Checkout]) {
        others = nextOthers
        if next != root {
            root = next
            session = nextSession
            let kept = drafts[next] ?? ProjectNotesModel(root: next, hub: hub)
            drafts[next] = kept
            notes = kept
            context = ContextModel(root: next, hub: hub)
            perm = PermModel(root: next, hub: hub)
            extensions = ExtensionsModel(root: next, hub: hub)
            tools = SessionToolsModel(root: next, session: nextSession, hub: hub)
            handoff = HandoffModel(root: next, hub: hub)
        } else if nextSession != session {
            session = nextSession
            tools = SessionToolsModel(root: next, session: nextSession, hub: hub)
        }
    }

    public var loadKey: String { "\(tab.rawValue)|\(root)|\(session ?? "")" }

    public func load() async {
        switch tab {
        case .notes: await notes.refresh()
        case .context: await context.load()
        case .perm: await perm.load()
        case .extensions: await extensions.load()
        case .session: await tools.load()
        case .handoff: await handoff.load()
        case .attach: break
        }
    }

    public func closing() {
        extensions.closing()
        handoff.closing()
        let dirty = notes
        if dirty.canSave { Task { await dirty.save() } }
    }
}
