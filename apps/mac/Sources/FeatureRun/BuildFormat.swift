import Foundation
import OrreryBridge
import OrreryUI

public enum BuildFormat {
    static let fileRows = 12

    public static func bytes(_ b: Double) -> String {
        let a = abs(b)
        if a >= 1_048_576 { return String(format: "%.2f MB", b / 1_048_576) }
        if a >= 1024 { return String(format: "%.1f KB", b / 1024) }
        return String(format: "%.0f B", b)
    }

    static func change(_ before: Double, _ after: Double, _ show: (Double) -> String) -> String {
        let d = after - before
        let delta = d > 0 ? " (+\(show(d)))" : d < 0 ? " (\(show(d)))" : ""
        return "\(show(before)) > \(show(after))\(delta)"
    }

    static func words(_ v: JSONValue?) -> [String] { v?.array?.compactMap(\.string) ?? [] }

    static func number(_ n: Double) -> String { String(Int(n)) }

    static func scalar(_ v: JSONValue) -> String {
        switch v {
        case .string(let s): s
        case .number(let n): n == n.rounded() ? number(n) : String(n)
        case .bool(let b): String(b)
        case .array: words(v).joined(separator: ", ")
        default: ""
        }
    }

    static func params(_ v: JSONValue?) -> [String: Any] {
        (v?.object ?? [:]).mapValues { scalar($0) as Any }
    }

    static func version(_ e: JSONValue) -> String {
        let name = e["versionName"].map(scalar) ?? ""
        let code = e["versionCode"].map(scalar) ?? ""
        if name.isEmpty { return code.isEmpty ? "" : "(\(code))" }
        return code.isEmpty ? name : "\(name) (\(code))"
    }

    static func identity(_ e: JSONValue) -> String {
        var parts = [e.text("applicationId"), version(e)]
        if let s = e.optNum("fileSize") { parts.append(bytes(s)) }
        return parts.filter { !$0.isEmpty }.joined(separator: " | ")
    }

    static func look(_ status: String) -> RunInfo.Look {
        switch status {
        case "ok": .ok
        case "warn": .warn
        case "fail": .fail
        default: .unknown
        }
    }

    static func statusName(_ status: String) -> String {
        HostL10n.t("buildCheck.status.\(["ok", "warn", "fail"].contains(status) ? status : "unknown")")
    }

    static func time(_ ms: Double) -> String {
        Date(timeIntervalSince1970: ms / 1000).formatted(.dateTime.year().month(.twoDigits).day(.twoDigits).hour().minute().locale(L.locale))
    }

    public static func checkRows(_ checked: JSONValue) -> [RunInfo] {
        guard let entry = checked["entry"], entry.object != nil else { return [] }
        var rows = [
            RunInfo(
                id: "file", title: entry.text("name"), detail: identity(entry), meta: checked.flag("skipped") ? HostL10n.t("buildCheck.skipped") : "",
                look: look(entry.text("status")), status: statusName(entry.text("status"))
            )
        ]
        for (i, c) in entry.objects("checks").enumerated() {
            let id = c.text("id")
            rows.append(RunInfo(
                id: "check:\(i)", title: HostL10n.t("buildCheck.check.\(id)"), detail: HostL10n.t("buildCheck.reason.\(id).\(c.text("reason"))", params(c["params"])),
                meta: c.opt("source").map { HostL10n.t("buildCheck.source.\($0)") } ?? "", look: look(c.text("status")), status: statusName(c.text("status"))
            ))
        }
        return rows
    }

    public static func historyRows(_ entries: [JSONValue]) -> [RunInfo] {
        entries.compactMap { e in
            guard let id = e.opt("id") else { return nil }
            var meta = e.optNum("at").map(time) ?? ""
            if e.flag("skipped") { meta = [meta, HostL10n.t("buildCheck.skipped")].filter { !$0.isEmpty }.joined(separator: " | ") }
            return RunInfo(id: id, title: e.text("name"), detail: identity(e), meta: meta, look: look(e.text("status")), status: statusName(e.text("status")))
        }
    }

    private static func value(_ unit: String, _ v: JSONValue?) -> String {
        guard let v, v != .null else { return HostL10n.t("buildCompare.none") }
        if unit == "text", let s = v.string { return String(s.prefix(12)) }
        guard let n = v.number else { return HostL10n.t("buildCompare.none") }
        switch unit {
        case "bytes": return bytes(n)
        case "flag": return HostL10n.t(n > 0 ? "buildCompare.yes" : "buildCompare.no")
        case "status":
            let ranks = ["ok", "unknown", "warn", "fail"]
            return statusName(ranks.indices.contains(Int(n)) ? ranks[Int(n)] : "unknown")
        default: return number(n)
        }
    }

    private static func metric(_ row: JSONValue) -> RunInfo {
        let id = row.text("id")
        let unit = row.text("unit")
        let detail = if unit == "bytes", let b = row.optNum("before"), let a = row.optNum("after") {
            change(b, a, bytes)
        } else {
            "\(value(unit, row["before"])) > \(value(unit, row["after"]))"
        }
        let trend = ["worse", "better", "same"].contains(row.text("trend")) ? row.text("trend") : "na"
        let look: RunInfo.Look = switch trend {
        case "worse": .warn
        case "better": .ok
        default: .unknown
        }
        return RunInfo(id: "metric:\(id)", title: HostL10n.t("buildCompare.metric.\(id)"), detail: detail, look: look, status: HostL10n.t("buildCompare.trend.\(trend)"))
    }

    public static func buildCompareRows(_ c: JSONValue) -> [RunInfo] {
        guard c["rows"]?.array != nil else { return [] }
        var rows = ["before", "after"].map { side -> RunInfo in
            let e = c[side] ?? .null
            return RunInfo(id: "side:\(side)", title: HostL10n.t(side == "before" ? "buildCompare.older" : "buildCompare.newer"), detail: "\(e.text("name")) | \(identity(e))")
        }
        rows += c.objects("rows").map(metric)
        for (key, label) in [("permissionsAdded", "buildCompare.permAdded"), ("permissionsRemoved", "buildCompare.permRemoved"), ("testAdsBefore", "buildCompare.adsBefore"), ("testAdsAfter", "buildCompare.adsAfter")] {
            let found = words(c["manifest"]?[key])
            if !found.isEmpty { rows.append(RunInfo(id: key, title: HostL10n.t(label), detail: found.joined(separator: ", "))) }
        }
        for (list, count, label) in [("added", "addedCount", "buildCompare.newFiles"), ("removed", "removedCount", "buildCompare.goneFiles")] where c.num(count) > 0 {
            let names = c.objects(list).prefix(fileRows).map { "\($0.text("name")) \($0.optNum("compressed").map(bytes) ?? "")" }
            rows.append(RunInfo(id: list, title: HostL10n.t(label, ["n": Int(c.num(count))]), detail: names.joined(separator: ", ")))
        }
        return rows
    }

    private static func sizeChange(_ v: JSONValue) -> String {
        switch (v["before"]?.optNum("compressed"), v["after"]?.optNum("compressed")) {
        case (let a?, let b?): change(a, b, bytes)
        case (let a?, nil): "-\(bytes(a))"
        case (nil, let b?): "+\(bytes(b))"
        default: ""
        }
    }

    private static func manifestRows(_ old: JSONValue, _ new: JSONValue) -> [RunInfo] {
        guard old.object != nil, new.object != nil else { return [] }
        guard let a = old["manifest"], let b = new["manifest"], a.object != nil, b.object != nil else {
            return [RunInfo(id: "manifest", title: HostL10n.t("apkSize.manifest.title"), detail: HostL10n.t("apkSize.manifest.missing"))]
        }
        var rows: [RunInfo] = []
        for (id, label) in [("pkg", "apkSize.manifest.pkg"), ("minSdk", "buildCompare.metric.minSdk"), ("targetSdk", "buildCompare.metric.targetSdk")] {
            let x = a[id].map(scalar) ?? "", y = b[id].map(scalar) ?? ""
            if !x.isEmpty && !y.isEmpty { rows.append(RunInfo(id: id, title: HostL10n.t(label), detail: "\(x) > \(y)")) }
        }
        if let x = a["debuggable"]?.bool, let y = b["debuggable"]?.bool {
            let yes = { (on: Bool) in HostL10n.t(on ? "buildCompare.yes" : "buildCompare.no") }
            rows.append(RunInfo(id: "debuggable", title: HostL10n.t("buildCompare.metric.debuggable"), detail: "\(yes(x)) > \(yes(y))"))
        }
        let pa = words(a["permissions"]), pb = words(b["permissions"])
        for (id, label, list) in [("permAdded", "buildCompare.permAdded", pb.filter { !pa.contains($0) }), ("permRemoved", "buildCompare.permRemoved", pa.filter { !pb.contains($0) })] {
            rows.append(RunInfo(id: id, title: HostL10n.t(label), detail: list.isEmpty ? HostL10n.t("buildCompare.noneListed") : list.joined(separator: ", ")))
        }
        return rows
    }

    public static func apkRows(diff: JSONValue, older: JSONValue, newer: JSONValue) -> [RunInfo] {
        guard diff.object != nil, let a = diff["before"], let b = diff["after"] else { return [] }
        var rows: [RunInfo] = []
        if !version(a).isEmpty || !version(b).isEmpty {
            rows.append(RunInfo(id: "version", title: HostL10n.t("apkSize.manifest.version"), detail: "\(version(a)) > \(version(b))"))
        }
        for (id, label) in [("fileSize", "apkSize.fileSize"), ("compressed", "apkSize.compressed"), ("size", "apkSize.uncompressed")] {
            if let x = a.optNum(id), let y = b.optNum(id) { rows.append(RunInfo(id: id, title: HostL10n.t(label), detail: change(x, y, bytes))) }
        }
        if let x = older.optNum("dexMethods"), let y = newer.optNum("dexMethods") {
            rows.append(RunInfo(id: "dex", title: HostL10n.t("buildCompare.metric.dexMethods"), detail: change(x, y, number)))
        }
        rows += manifestRows(older, newer)
        for g in diff.objects("groups") where g["before"] != g["after"] {
            let kind = g.opt("kind") ?? "other"
            rows.append(RunInfo(id: "group:\(g.text("id"))", title: HostL10n.t("apkSize.group.\(kind)", ["sub": g.text("sub")]), detail: sizeChange(g)))
        }
        for (list, total, label) in [("added", "addedCount", "apkSize.compare.added"), ("removed", "removedCount", "apkSize.compare.removed"), ("changed", "changedCount", "apkSize.compare.changed")] where diff.num(total) > 0 {
            let names = diff.objects(list).prefix(fileRows).map { "\($0.text("name")) \(sizeChange($0))" }
            rows.append(RunInfo(id: list, title: HostL10n.t(label, ["n": Int(diff.num(total))]), detail: names.joined(separator: ", ")))
        }
        if diff.num("addedCount") + diff.num("removedCount") + diff.num("changedCount") == 0 {
            rows.append(RunInfo(id: "nofiles", title: L.s("m5.apk.files"), detail: HostL10n.t("apkSize.compare.noFiles")))
        }
        return rows
    }
}
