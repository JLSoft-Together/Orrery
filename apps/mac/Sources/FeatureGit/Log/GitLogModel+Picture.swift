import Foundation
import OrreryBridge

extension GitLogModel {
    func loadPicture(root: String, hash: String, file: GitCommitFile, token mine: Int) {
        logPicture = ChangePicture(path: file.path)
        diffPhase = .ready
        let source = rangeModel.source
        let oldPath = file.origPath ?? file.path
        Task { [weak self] in
            func side(_ rev: String, _ path: String) async -> PictureSide {
                do {
                    return PictureRules.side(try await source.blob(repo: root, rev: rev, path: path, cap: PictureRules.maxBytes))
                } catch {
                    return .failed(PictureRules.errorKey(nil))
                }
            }
            var next = ChangePicture(path: file.path, loading: false)
            if file.kind != "added" { next.old = await side(hash + "^", oldPath) }
            if file.kind != "deleted" { next.new = await side(hash, file.path) }
            guard let self, mine == self.diffToken else { return }
            self.logPicture = next
        }
    }
}
