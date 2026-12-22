import Foundation

extension GitLogModel {
    public func openRange() async {
        guard let root = snap.root else { return }
        await rangeModel.show(root: root)
    }

    func pickRange(_ hash: String) {
        rangeModel.close()
        revealCommit(hash)
    }
}
