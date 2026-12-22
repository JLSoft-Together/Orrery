import Foundation
import Observation
import OrreryBridge

public struct LocaleRow: Equatable, Sendable, Identifiable {
    public static let promptMax = 40

    public var id: String
    public var locale: String
    public var file: String
    public var missing: [String]
    public var missingCount: Int
    public var extraCount: Int
    public var sameCount: Int
    public var broken: Bool

    public var look: RunInfo.Look {
        broken ? .fail : missingCount > 0 ? .warn : extraCount > 0 || sameCount > 0 ? .unknown : .ok
    }

    public var statusKey: String {
        broken ? "run.i18n.unreadable" : missingCount > 0 ? "run.i18n.gap" : extraCount > 0 || sameCount > 0 ? "run.i18n.review" : "run.i18n.complete"
    }

    public var missingList: String {
        let shown = missing.prefix(Self.promptMax)
        let more = max(missingCount - shown.count, 0)
        return shown.joined(separator: ", ") + (more > 0 ? " (+\(more))" : "")
    }
}

public struct LocaleSetRows: Equatable, Sendable, Identifiable {
    public var id: Int
    public var kind: String
    public var dir: String
    public var base: String
    public var baseKeys: Int
    public var locales: [LocaleRow]
}

@MainActor
@Observable
public final class I18nModel {
    public let root: String
    public private(set) var sets: Load<[LocaleSetRows]> = .idle
    public private(set) var truncated = false
    public private(set) var error: String?
    @ObservationIgnored private let hub: ChannelHub
    @ObservationIgnored private var generation = 0

    public init(hub: ChannelHub, root: String) {
        self.hub = hub
        self.root = root
    }

    static func parse(_ v: JSONValue) -> [LocaleSetRows] {
        v.objects("sets").enumerated().map { i, s in
            let locales = s.objects("locales").enumerated().map { j, l in
                let counts = l["counts"] ?? .null
                return LocaleRow(
                    id: "\(i):\(j)", locale: l.text("locale"), file: l.strings("files").first ?? "",
                    missing: l.objects("missing").compactMap { $0.opt("key") },
                    missingCount: Int(counts.num("missing")), extraCount: Int(counts.num("extra")), sameCount: Int(counts.num("same")),
                    broken: l.opt("error") != nil
                )
            }
            let base = s["base"] ?? .null
            return LocaleSetRows(id: i, kind: s.opt("kind") ?? "json", dir: s.text("dir"), base: base.text("locale"), baseKeys: Int(base.num("keys")), locales: locales)
        }
    }

    public var localeCount: Int { (sets.value ?? []).reduce(0) { $0 + $1.locales.count } }
    public var gapCount: Int { (sets.value ?? []).flatMap(\.locales).filter { $0.missingCount > 0 }.count }
    public var missingTotal: Int { (sets.value ?? []).flatMap(\.locales).reduce(0) { $0 + $1.missingCount } }

    public func prompt(_ set: LocaleSetRows, _ row: LocaleRow) -> String {
        RunText.t("run.i18n.prompt", ["locale": row.locale, "base": set.base, "dir": set.dir, "keys": row.missingList])
    }

    public func openPath(_ row: LocaleRow) -> String? {
        row.file.isEmpty ? nil : RunText.join(root, row.file)
    }

    public func load() async {
        generation += 1
        let mine = generation
        sets = .loading
        error = nil
        truncated = false
        let r = await hub.call("ccm:i18n-scan", [.string(root)])
        guard mine == generation else { return }
        switch r {
        case .success(let v) where v.flag("ok"):
            truncated = v.flag("truncated")
            sets = .ready(Self.parse(v))
        case .success(let v):
            error = RunText.t("run.i18n.failed", ["error": v.opt("error") ?? "failed"])
            sets = .ready([])
        case .failure(let e):
            sets = .failed(e)
        }
    }
}
