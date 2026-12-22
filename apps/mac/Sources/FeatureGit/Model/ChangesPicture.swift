import AppKit
import OrreryBridge
import OrreryUI

public enum PictureSide: Equatable {
    case absent
    case shown(Data, NSImage)
    case failed(String)

    public var image: NSImage? {
        if case .shown(_, let i) = self { return i }
        return nil
    }

    public static func == (a: PictureSide, b: PictureSide) -> Bool {
        switch (a, b) {
        case (.absent, .absent): true
        case (.shown(let x, _), .shown(let y, _)): x == y
        case (.failed(let x), .failed(let y)): x == y
        default: false
        }
    }
}

public struct ChangePicture: Equatable {
    public var path: String
    public var loading = true
    public var old = PictureSide.absent
    public var new = PictureSide.absent
}

enum PictureRules {
    static let extensions: Set<String> = ["png", "jpg", "jpeg", "gif", "webp", "ico", "bmp", "avif"]
    static let maxBytes = 32 << 20
    static let lfsPrefix = Data("version https://git-lfs.github.com/spec/".utf8)

    static func applies(_ path: String) -> Bool {
        extensions.contains((path as NSString).pathExtension.lowercased())
    }

    static func side(_ data: Data) -> PictureSide {
        if data.count < 1024, data.starts(with: lfsPrefix) { return .failed("git.m2b.image.err.lfs") }
        if data.count > maxBytes { return .failed("git.m2b.image.err.tooLarge") }
        guard let image = NSImage(data: data), image.size.width > 0 else { return .failed("git.m2b.image.err.unsupported") }
        return .shown(data, image)
    }

    static func errorKey(_ code: String?) -> String {
        switch code {
        case "too-large": "git.m2b.image.err.tooLarge"
        case "unsupported": "git.m2b.image.err.unsupported"
        case "denied": "git.m2b.image.err.denied"
        default: "git.m2b.image.err.failed"
        }
    }

    static func old(_ reply: Result<JSONValue, ChannelError>) -> PictureSide {
        guard case .success(let v) = reply else { return .failed(errorKey(nil)) }
        if v["ok"]?.bool == true {
            guard let url = v["dataUrl"]?.string, let comma = url.range(of: ";base64,"), let data = Data(base64Encoded: String(url[comma.upperBound...])) else { return .failed(errorKey(nil)) }
            return side(data)
        }
        let code = v["error"]?.string
        return code == "missing" ? .absent : .failed(errorKey(code))
    }

    static func newFile(_ reply: Result<JSONValue, ChannelError>) async -> PictureSide {
        guard case .success(let v) = reply else { return .failed(errorKey(nil)) }
        switch v["kind"]?.string {
        case "image":
            let path = v["path"]?.string ?? ""
            let data = await Task.detached(priority: .userInitiated) { () -> Data? in
                let size = (try? FileManager.default.attributesOfItem(atPath: path))?[.size] as? NSNumber
                guard let size, size.intValue <= maxBytes else { return nil }
                return FileManager.default.contents(atPath: path)
            }.value
            return data.map { side($0) } ?? .failed(errorKey(nil))
        case "missing": return .absent
        case "denied": return .failed(errorKey("denied"))
        default: return .failed(errorKey(nil))
        }
    }
}

extension ChangesModel {
    func loadPicture(_ change: GitFileChange, _ mine: Int) async {
        guard let core, PictureRules.applies(change.path) else {
            picture = nil
            return
        }
        if picture?.path != change.path { picture = ChangePicture(path: change.path) }
        let top = await git.root(repo: repo)
        let old = await core.call("ccm:git-show-image", [.object(["root": .string(top), "path": .string(change.oldPath ?? change.path)])])
        guard mine == token else { return }
        var next = ChangePicture(path: change.path, loading: false)
        next.old = PictureRules.old(old)
        if change.kind != .deleted {
            let reply = await core.call("ccm:read-file", [.string(top + "/" + change.path)])
            guard mine == token else { return }
            next.new = await PictureRules.newFile(reply)
        }
        guard mine == token else { return }
        picture = next
    }
}
