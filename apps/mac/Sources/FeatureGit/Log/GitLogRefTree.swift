import Foundation
import OrreryBridge
import OrreryUI

public struct LogRefNode: KitOutlineItem, Equatable, Sendable {
    public enum Kind: Sendable, Equatable { case head, section, folder, ref }

    public var id: String
    public var kind: Kind
    public var title: String
    public var ref = ""
    public var name = ""
    public var refKind = ""
    public var current = false
    public var tracked = false
    public var ahead = 0
    public var behind = 0
    public var gone = false
    public var favorite = false
    public var children: [LogRefNode]?

    public var isRef: Bool { kind == .ref }
    public var isBranch: Bool { isRef && (refKind == "local" || (refKind == "remote" && !ref.hasSuffix("/HEAD"))) }
}

public struct LogRefOptions: Sendable, Equatable {
    public var favorites: Set<String> = []
    public var group = true
    public var tags = true

    public init(favorites: Set<String> = [], group: Bool = true, tags: Bool = true) {
        self.favorites = favorites
        self.group = group
        self.tags = tags
    }
}

extension LogRefNode {
    public func a11yLabel(title: String, picked: Bool = false) -> String {
        guard isRef || kind == .head else { return title }
        let aheadText: String? = ahead > 0 ? L.f("log.refs.ahead", ahead) : nil
        let behindText: String? = behind > 0 ? L.f("log.refs.behind", behind) : nil
        return A11yText.joined(
            title,
            refKind == "tag" ? L.s("log.refs.tag") : nil,
            current ? L.s("log.refs.current") : nil,
            favorite ? L.s("log.refs.favoriteMark") : nil,
            tracked ? L.s("log.refs.tracked") : nil,
            aheadText, behindText,
            gone ? L.s("log.refs.gone") : nil,
            picked ? L.s("log.refs.picked") : nil
        )
    }
}

public enum LogRefTree {
    struct Leaf {
        var ref: String
        var name: String
        var kind: String
        var current = false
        var tracked = false
        var ahead = 0
        var behind = 0
        var gone = false
        var favorite = false
    }

    public static func build(_ refs: GitLogRefs, headBranch: String?, filter: String, opts: LogRefOptions) -> [LogRefNode] {
        let q = filter.trimmingCharacters(in: .whitespacesAndNewlines).lowercased()
        let filtering = !q.isEmpty
        let matches: (String) -> Bool = { q.isEmpty || $0.lowercased().contains(q) }
        var out = [LogRefNode(id: "head", kind: .head, title: "head")]

        let local = refs.local.filter { matches($0.name) }.map { l in
            Leaf(
                ref: l.ref, name: l.name, kind: "local", current: headBranch == l.name,
                tracked: !(l.upstream ?? "").isEmpty, ahead: l.ahead ?? 0, behind: l.behind ?? 0, gone: l.gone ?? false,
                favorite: opts.favorites.contains(l.ref)
            )
        }
        if !(filtering && local.isEmpty) {
            out.append(LogRefNode(id: "local", kind: .section, title: "local", children: nest(local, base: "local", strip: "", opts: opts)))
        }

        let remotes: [(String, [Leaf])] = refs.remotes.map { g in
            (g.name, g.refs.filter { matches($0.name) }.map { plain($0, "remote", opts) })
        }
        if !(filtering && remotes.allSatisfy { $0.1.isEmpty }) {
            let kids = remotes.compactMap { name, leaves -> LogRefNode? in
                if filtering && leaves.isEmpty { return nil }
                let id = "remote/\(name)"
                return LogRefNode(id: id, kind: .folder, title: name, children: nest(leaves, base: id, strip: "\(name)/", opts: opts))
            }
            out.append(LogRefNode(id: "remote", kind: .section, title: "remote", children: kids))
        }

        if opts.tags {
            let tags = refs.tags.filter { matches($0.name) }.map { plain($0, "tag", opts) }
            if !(filtering && tags.isEmpty) {
                out.append(LogRefNode(id: "tags", kind: .section, title: "tags", children: nest(tags, base: "tags", strip: "", opts: opts)))
            }
        }
        return out
    }

    static func plain(_ r: GitLogRef, _ kind: String, _ opts: LogRefOptions) -> Leaf {
        Leaf(ref: r.ref, name: r.name, kind: kind, favorite: opts.favorites.contains(r.ref))
    }

    static func nest(_ leaves: [Leaf], base: String, strip: String, opts: LogRefOptions) -> [LogRefNode] {
        let cut = strip.count
        var folders: [(String, [Leaf])] = []
        var direct: [Leaf] = []
        for l in leaves {
            let rest = String(l.name.dropFirst(cut))
            if opts.group, let slash = rest.firstIndex(of: "/") {
                let f = String(rest[..<slash])
                if let i = folders.firstIndex(where: { $0.0 == f }) { folders[i].1.append(l) } else { folders.append((f, [l])) }
            } else {
                direct.append(l)
            }
        }
        let ordered = direct.filter(\.favorite) + direct.filter { !$0.favorite }
        var nodes = ordered.map { l in
            LogRefNode(
                id: "r:\(l.ref)", kind: .ref, title: String(l.name.dropFirst(cut)), ref: l.ref, name: l.name, refKind: l.kind,
                current: l.current, tracked: l.tracked, ahead: l.ahead, behind: l.behind, gone: l.gone, favorite: l.favorite
            )
        }
        for (f, list) in folders {
            let id = "\(base)/\(f)"
            nodes.append(LogRefNode(id: id, kind: .folder, title: f, children: nest(list, base: id, strip: "\(strip)\(f)/", opts: opts)))
        }
        return nodes
    }

    public static func expandableIDs(_ nodes: [LogRefNode]) -> [String] {
        nodes.flatMap { n -> [String] in
            guard let kids = n.children else { return [] }
            return [n.id] + expandableIDs(kids)
        }
    }

    public static func flatten(_ nodes: [LogRefNode]) -> [LogRefNode] {
        nodes.flatMap { [$0] + flatten($0.children ?? []) }
    }

    public static func find(_ nodes: [LogRefNode], id: String) -> LogRefNode? {
        flatten(nodes).first { $0.id == id }
    }
}
