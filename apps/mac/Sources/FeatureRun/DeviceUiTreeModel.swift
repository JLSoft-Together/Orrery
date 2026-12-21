import Foundation
import Observation
import OrreryBridge

struct UiNode: Equatable, Identifiable {
    var id: Int
    var parent: Int
    var depth: Int
    var cls: String
    var resId: String
    var text: String
    var desc: String
    var pkg: String
    var bounds: [Int]
    var clickable: Bool
    var focusable: Bool

    var width: Int { max(0, (bounds.count == 4 ? bounds[2] - bounds[0] : 0)) }
    var height: Int { max(0, (bounds.count == 4 ? bounds[3] - bounds[1] : 0)) }
    var shortClass: String { cls.split(separator: ".").last.map(String.init) ?? cls }
    var shortId: String { resId.split(separator: "/").last.map(String.init) ?? resId }
}

enum UiIssue: String, Equatable, CaseIterable {
    case missingLabel, smallTarget
}

struct UiTreeData: Equatable {
    var nodes: [UiNode]
    var rotation: Int
    var density: Double?
    var issues: [Int: Set<UiIssue>]
}

enum UiA11y {
    static let minTargetDp = 48.0

    static func issues(_ nodes: [UiNode], density: Double?) -> [Int: Set<UiIssue>] {
        var labelled = Set<Int>()
        for n in nodes where !n.text.isEmpty || !n.desc.isEmpty {
            var p = n.id
            while p >= 0, p < nodes.count, labelled.insert(p).inserted { p = nodes[p].parent }
        }
        var out: [Int: Set<UiIssue>] = [:]
        let minPx = density.map { minTargetDp * $0 / 160 }
        for n in nodes where n.clickable {
            var set = Set<UiIssue>()
            if !labelled.contains(n.id) { set.insert(.missingLabel) }
            if let minPx, n.width > 0, n.height > 0, Double(min(n.width, n.height)) < minPx { set.insert(.smallTarget) }
            if !set.isEmpty { out[n.id] = set }
        }
        return out
    }

    static func parse(_ v: JSONValue) -> UiTreeData {
        let nodes = v.objects("nodes").enumerated().map { i, n in
            UiNode(
                id: i, parent: ToolInt.safe(n.num("parent")), depth: ToolInt.count(n.num("depth")), cls: n.text("cls"), resId: n.text("resId"),
                text: n.text("text"), desc: n.text("desc"), pkg: n.text("pkg"),
                bounds: (n["bounds"]?.array ?? []).compactMap { $0.number.map { ToolInt.safe($0) } }, clickable: n.flag("clickable"), focusable: n.flag("focusable")
            )
        }
        let density = v.optNum("density")
        return UiTreeData(nodes: nodes, rotation: ToolInt.safe(v.num("rotation")), density: density, issues: issues(nodes, density: density))
    }
}

@MainActor
@Observable
public final class DeviceUiTreeModel {
    let id: String
    @ObservationIgnored let hub: ChannelHub
    @ObservationIgnored private var gen = 0
    var state: ToolLoad<UiTreeData> = .idle
    var shot: CaptureShot?
    public var query = ""
    public var onlyIssues = false
    public var showOverlay = true
    public var selected: Int?

    public init(id: String, hub: ChannelHub) {
        self.id = id
        self.hub = hub
    }

    public func load() async {
        gen += 1
        let g = gen
        state = .loading
        selected = nil
        async let dump = hub.call("ccm:dev-uidump", [.string(id)])
        async let cap = hub.call("ccm:dev-screencap", [.string(id)])
        let (d, c) = await (dump, cap)
        guard g == gen else { return }
        if case .success(let v) = c, v["ok"]?.bool == true { shot = DeviceCaptureModel.shot(v) } else { shot = nil }
        switch DeviceToolCall.outcome(d) {
        case .failure(let f): state = .failed(f.text)
        case .success(let v): state = .ready(UiA11y.parse(v))
        }
    }

    var visible: [UiNode] {
        guard let d = state.value else { return [] }
        let q = query.trimmingCharacters(in: .whitespaces).lowercased()
        return d.nodes.filter { n in
            if onlyIssues, d.issues[n.id] == nil { return false }
            if q.isEmpty { return true }
            return [n.cls, n.resId, n.text, n.desc].contains { $0.lowercased().contains(q) }
        }
    }

    var issueCount: Int { state.value?.issues.count ?? 0 }
    var selectedNode: UiNode? {
        guard let s = selected, let d = state.value, s >= 0, s < d.nodes.count else { return nil }
        return d.nodes[s]
    }
}
