import Foundation

public enum SecretKind: String, Sendable, CaseIterable {
    case github, aws, openai, slack, cloudflare
    case privateKey = "private-key"
    case env, assignment

    public var key: String { "tools.secret.kind.\(rawValue)" }
}

public struct SecretHit: Sendable, Equatable {
    public var path: String
    public var line: Int
    public var kind: SecretKind
    public var masked: String
}

public struct SecretKindGroup: Sendable, Equatable {
    public var kind: SecretKind
    public var hits: [SecretHit]
}

public struct SecretFileGroup: Sendable, Equatable, Identifiable {
    public var path: String
    public var kinds: [SecretKindGroup]

    public var id: String { path }
    public var count: Int { kinds.reduce(0) { $0 + $1.hits.count } }
}

public enum SecretScan {
    public static let noticeAfter: TimeInterval = 0.3
    static let maxHits = 200
    static let maxLine = 4096

    public static func shouldNotice(elapsed: TimeInterval) -> Bool { elapsed > noticeAfter }

    public static func scan(_ files: [(path: String, text: String)]) -> [SecretHit] {
        var hits: [SecretHit] = []
        func push(_ h: SecretHit) {
            if hits.count < maxHits, !hits.contains(where: { $0.path == h.path && $0.line == h.line && $0.kind == h.kind }) { hits.append(h) }
        }
        for f in files {
            let template = SecretRules.isTemplate(f.path)
            if !template {
                for (i, raw) in f.text.components(separatedBy: "\n").enumerated() {
                    let line = raw.hasSuffix("\r") ? String(raw.dropLast()) : raw
                    guard line.utf8.count <= maxLine else { continue }
                    for (kind, masked) in SecretRules.scanLine(path: f.path, line: line) {
                        push(SecretHit(path: f.path, line: i + 1, kind: kind, masked: masked))
                    }
                }
            }
            if !template, SecretRules.isEnv(f.path), !f.text.isEmpty {
                push(SecretHit(path: f.path, line: 1, kind: .env, masked: SecretRules.mask(SecretRules.baseName(f.path))))
            }
        }
        return hits
    }

    public static func group(_ hits: [SecretHit]) -> [SecretFileGroup] {
        var order: [String] = []
        for h in hits where !order.contains(h.path) { order.append(h.path) }
        return order.map { path in
            let mine = hits.filter { $0.path == path }.sorted { $0.line < $1.line }
            let kinds = SecretKind.allCases.compactMap { k -> SecretKindGroup? in
                let h = mine.filter { $0.kind == k }
                return h.isEmpty ? nil : SecretKindGroup(kind: k, hits: h)
            }
            return SecretFileGroup(path: path, kinds: kinds)
        }
    }

    public static func without(_ hits: [SecretHit], path: String) -> [SecretHit] {
        hits.filter { $0.path != path }
    }
}
