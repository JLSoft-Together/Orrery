import Foundation
import OrreryBridge

public enum LaunchWebURL {
    public static let devKey = "ccm.mac.launch.devUrl.v1"
    public static let maxLength = WebURL.maxLength

    public static func normalize(_ text: String) -> URL? { WebURL.normalize(text) }

    public static func isOpenable(_ url: URL) -> Bool { WebURL.isOpenable(url) }

    public static func display(_ url: URL) -> String {
        let host = url.host ?? ""
        let port = url.port.map { ":\($0)" } ?? ""
        return host + port + (url.path == "/" ? "" : url.path)
    }
}
