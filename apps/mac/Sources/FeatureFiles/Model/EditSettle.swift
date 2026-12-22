import Foundation

extension FilesModel {
    public static let outlineDelay = Duration.milliseconds(400)

    public static func settle() async {
        try? await Task.sleep(for: outlineDelay)
    }
}
