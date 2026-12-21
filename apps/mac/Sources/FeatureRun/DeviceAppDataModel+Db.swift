import Foundation
import OrreryBridge
import OrreryUI

enum DbCell: Equatable {
    case null
    case text(String)
    case number(String)
    case blob(Int)

    static let textMax = 400

    var shown: String {
        switch self {
        case .null: return "NULL"
        case .text(let s): return s.count > Self.textMax ? String(s.prefix(Self.textMax)) + "…" : s
        case .number(let s): return s
        case .blob(let n): return L.f("devtools.data.blob", n)
        }
    }
}

struct DbRows: Equatable {
    var columns: [String]
    var rows: [[DbCell]]
    var total: Double?
    var truncated: Bool
}

struct DbViewState: Equatable {
    var table: String?
    var page = 0
    var rows: DbLoad = .idle
    var sql = ""
    var showQuery = false
    var revealSensitive = false
}

enum DbLoad: Equatable {
    case idle, loading
    case ready(DbRows)
    case failed(String)

    var value: DbRows? {
        if case .ready(let r) = self { return r }
        return nil
    }
}

enum DbRules {
    static let pageSize = 200

    static func isSensitive(column: String) -> Bool { PrefMask.isSensitive(column) }

    static func parse(_ v: JSONValue) -> DbRows {
        let rows = (v["rows"]?.array ?? []).map { row in
            (row.array ?? []).map(cell)
        }
        return DbRows(columns: v.strings("columns"), rows: rows, total: v.optNum("total"), truncated: v.flag("truncated"))
    }

    static func cell(_ c: JSONValue) -> DbCell {
        switch c {
        case .null: return .null
        case .string(let s): return .text(s)
        case .number(let n): return .number(n == n.rounded() && abs(n) < 1e15 ? String(Int64(n)) : String(n))
        case .bool(let b): return .number(b ? "1" : "0")
        case .object(let o): return .blob(ToolInt.count(o["blob"]?.number ?? 0))
        case .array: return .null
        }
    }

    static func lastPage(total: Double?) -> Int? {
        guard let total else { return nil }
        return max(0, (ToolInt.count(total) - 1) / pageSize)
    }
}

extension DeviceAppDataModel {
    var dbHandle: String? {
        if case .ready(let d) = detail, case .db(let h, _, _) = d.kind { return h }
        return nil
    }

    func openTable(_ name: String, page: Int = 0) async {
        guard let handle = dbHandle else { return }
        detailGen += 1
        let g = detailGen
        dbView.table = name
        dbView.page = page
        dbView.showQuery = false
        dbView.rows = .loading
        let r = DeviceToolCall.outcome(await hub.call("ccm:appdata-db-rows", [.string(handle), .string(name), .number(Double(page))]))
        guard g == detailGen else { return }
        switch r {
        case .failure(let f): dbView.rows = .failed(f.text)
        case .success(let v): dbView.rows = .ready(DbRules.parse(v))
        }
    }

    func turnPage(_ delta: Int) async {
        guard let t = dbView.table, !dbView.showQuery else { return }
        let next = dbView.page + delta
        guard next >= 0 else { return }
        if let last = DbRules.lastPage(total: dbView.rows.value?.total), next > last { return }
        await openTable(t, page: next)
    }

    func closeTable() {
        detailGen += 1
        dbView.table = nil
        dbView.page = 0
        dbView.rows = .idle
        dbView.showQuery = false
    }

    func showQuery() {
        detailGen += 1
        dbView.table = nil
        dbView.showQuery = true
        dbView.rows = .idle
    }

    func runQuery() async {
        guard let handle = dbHandle else { return }
        let sql = dbView.sql.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !sql.isEmpty else { return }
        detailGen += 1
        let g = detailGen
        dbView.rows = .loading
        let r = DeviceToolCall.outcome(await hub.call("ccm:appdata-db-query", [.string(handle), .string(sql)]))
        guard g == detailGen else { return }
        switch r {
        case .failure(let f): dbView.rows = .failed(f.text)
        case .success(let v): dbView.rows = .ready(DbRules.parse(v))
        }
    }
}
