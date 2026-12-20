import Foundation

enum SnapDefaults {
    static func make(_ prefix: String) -> UserDefaults {
        let d = UserDefaults(suiteName: "\(prefix)-\(UUID().uuidString)")!
        d.set("system", forKey: "ccm.font.ui")
        d.set("system", forKey: "ccm.font.code")
        return d
    }
}
