import Foundation

public enum PlanScan {
    static func mtimeMs(_ attrs: [FileAttributeKey: Any]) -> Int64? {
        (attrs[.modificationDate] as? Date).map { Int64(($0.timeIntervalSince1970 * 1000).rounded()) }
    }

    static func read(_ path: String) -> PlanFile? {
        let fm = FileManager.default
        guard let attrs = try? fm.attributesOfItem(atPath: path),
              (attrs[.type] as? FileAttributeType) == .typeRegular,
              ((attrs[.size] as? NSNumber)?.intValue ?? .max) <= PlanParse.maxBytes,
              let mtime = mtimeMs(attrs),
              let data = fm.contents(atPath: path),
              let text = String(data: data, encoding: .utf8)
        else { return nil }
        let name = (path as NSString).lastPathComponent
        return PlanFile(path: path, name: name, mtimeMs: mtime, items: PlanParse.parseItems(text))
    }

    public static func scan(root: String) -> [PlanFile] {
        let fm = FileManager.default
        var files: [PlanFile] = []
        for base in [root, (root as NSString).appendingPathComponent(".planning")] {
            guard let names = try? fm.contentsOfDirectory(atPath: base) else { continue }
            for n in names where PlanParse.isPlanFile(n) {
                if let f = read((base as NSString).appendingPathComponent(n)) { files.append(f) }
            }
        }
        return Array(PlanParse.sorted(files).prefix(PlanParse.maxFiles))
    }

    public static func writeToggle(_ file: PlanFile, item: PlanItem) -> Result<PlanFile, PlanError> {
        let fm = FileManager.default
        guard let attrs = try? fm.attributesOfItem(atPath: file.path), let mtime = mtimeMs(attrs) else { return .failure(.io) }
        if ((attrs[.size] as? NSNumber)?.intValue ?? 0) > PlanParse.maxBytes { return .failure(.tooLarge) }
        if mtime != file.mtimeMs { return .failure(.stale) }
        guard let data = fm.contents(atPath: file.path), let text = String(data: data, encoding: .utf8) else { return .failure(.io) }
        let next: String
        do { next = try PlanParse.toggleItem(text, item) } catch { return .failure(error) }
        do { try next.write(toFile: file.path, atomically: true, encoding: .utf8) } catch { return .failure(.io) }
        guard let fresh = read(file.path) else { return .failure(.io) }
        return .success(fresh)
    }
}
