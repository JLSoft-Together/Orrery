import Foundation
import OrreryBridge

extension NewSessionModel {
    func applyProjectDefault() {
        guard machine?.info.isLocal ?? true, let d = LaunchProjectDefaults.find(projectPath, in: defaults), let a = LaunchAgent(rawValue: d.agent) else {
            selectedTemplateId = nil
            return
        }
        applyingDefault = true
        defer { applyingDefault = false }
        agent = a
        if let m = a.models.first(where: { $0.cliName == d.model }) { model = m }
        selectedTemplateId = d.template.flatMap { id in templates.list.contains { $0.id == id && $0.agent == a.rawValue } ? id : nil }
    }

    public var resumeView: LaunchResumeView {
        guard machine?.info.isLocal ?? false, let project = projectPath else { return LaunchResumeView(rows: [], more: 0, loaded: true) }
        return LaunchResume.view(cachedResume(project), expanded: resumeExpanded)
    }

    func cachedResume(_ project: String) -> LaunchResumeList {
        let stamp = hooks.stamp()
        if let c = resumeCache, c.project == project, c.stamp == stamp { return c.list }
        let list = hooks.resume(project)
        resumeCache = (project, stamp, list)
        return list
    }

    public func retryResume() {
        resumeTimedOut = false
        resumeCache = nil
        hooks.retry()
    }

    public func resumeRequest(_ item: LaunchResumeItem) -> LaunchRequest? {
        guard block == nil, machine?.info.isLocal ?? false else { return nil }
        return LaunchRequest(machine: machineId, cwd: item.cwd, agent: agent, project: projectPath, resume: item)
    }

    public var quickRows: [LaunchQuickRow] {
        let local = machine?.info.isLocal ?? false
        return LaunchQuick.rows(LaunchQuickContext(local: local, hasProject: projectPath != nil, isRepo: projectPath.map(hooks.isRepo) ?? false, hasDevUrl: devUrlValue != nil))
    }

    public func quickAction(_ kind: LaunchQuickKind) -> LaunchQuickAction? {
        guard quickRows.first(where: { $0.kind == kind })?.enabled == true else { return nil }
        if kind == .devUrl { return devUrlValue.map { .open($0) } }
        if kind == .browser {
            toggleUrlField()
            return nil
        }
        return LaunchQuick.action(kind, project: projectPath)
    }
}
