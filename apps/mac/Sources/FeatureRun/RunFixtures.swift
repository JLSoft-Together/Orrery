import Foundation
import OrreryBridge

public enum RunFixtures {
    private static func json(_ text: String) -> JSONValue {
        JSONValue.parse(text) ?? .null
    }

    public static let replies: [String: JSONValue] = [
        "ccm:run-detect": json(#"{"root":"/Users/demo/work/app","projects":[{"kind":"flutter","dir":"/Users/demo/work/app","name":"app","type":"app","platforms":["android","ios"]}],"at":1}"#),
        "ccm:run-configs": json(#"[{"id":"debug","name":"app (debug)","type":"flutter"},{"id":"profile","name":"app (profile)","type":"flutter"}]"#),
        "ccm:run-devices": json(#"[{"id":"emulator-5554","name":"Pixel 8 API 35","platform":"android","emulator":true,"state":"ready"},{"id":"R58M","name":"Galaxy S23","platform":"android","emulator":false,"state":"ready"}]"#),
        "ccm:run-history-list": json(#"[{"id":"h1","project":"app","config":"app (debug)","device":"Pixel 8 API 35","start":1,"exitCode":0,"lines":1320},{"id":"h2","project":"app","config":"app (debug)","device":"Galaxy S23","start":2,"exitCode":1,"lines":410,"pinned":true}]"#),
        "ccm:dev-snapshot": json(#"{"adb":"35.0.2","autoConnect":true,"devices":[{"id":"emulator-5554","state":"ready","transport":"usb","model":"sdk_gphone64","name":"Pixel 8 API 35","online":true},{"id":"192.168.1.31:5555","state":"ready","transport":"wifi","model":"SM-S911B","name":"Galaxy S23","online":true}]}"#),
        "ccm:avd-list": json(#"{"ok":true,"avds":[{"name":"Pixel_8_API_35","displayName":"Pixel 8 API 35","api":35,"serial":"emulator-5554"},{"name":"Tablet_API_34","displayName":"Tablet API 34","api":34,"serial":null}]}"#),
    ]
}
