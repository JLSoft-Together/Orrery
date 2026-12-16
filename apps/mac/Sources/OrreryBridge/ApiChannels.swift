import Foundation

public struct ApiChannel: Sendable, Hashable {
    public let name: String
    public let coalesce: Bool

    public init(_ name: String, coalesce: Bool = false) {
        self.name = name
        self.coalesce = coalesce
    }
}

public enum ApiCatalog {
    public static let shell: [ApiChannel] = [
        ApiChannel("ccm:editor-dirty"),
        ApiChannel("ccm:editor-save-reply"),
        ApiChannel("ccm:pick-folder"),
        ApiChannel("ccm:open-external"),
        ApiChannel("ccm:appearance"),
        ApiChannel("ccm:locale"),
        ApiChannel("ccm:login-item"),
        ApiChannel("ccm:orrery-reply"),
        ApiChannel("ccm:orrery-ready"),
        ApiChannel("ccm:focus-reply"),
        ApiChannel("ccm:menu-toast-sync"),
        ApiChannel("ccm:badge"),
        ApiChannel("ccm:tray-waiting"),
        ApiChannel("ccm:clipboard-image"),
        ApiChannel("ccm:clipboard-image-file"),
    ]

    public static let layouts: [ApiChannel] = [
        ApiChannel("ccm:layouts-list", coalesce: true),
        ApiChannel("ccm:layouts-save"),
        ApiChannel("ccm:layouts-delete"),
        ApiChannel("ccm:layouts-start"),
    ]

    public static let cmdhist: [ApiChannel] = [
        ApiChannel("ccm:cmdhist-list", coalesce: true),
        ApiChannel("ccm:cmdhist-add"),
        ApiChannel("ccm:cmdhist-remove"),
    ]

    public static let prompts: [ApiChannel] = [
        ApiChannel("ccm:prompts-get", coalesce: true),
        ApiChannel("ccm:prompts-set"),
        ApiChannel("ccm:prompts-export"),
        ApiChannel("ccm:prompts-import"),
    ]

    public static let restore: [ApiChannel] = [
        ApiChannel("ccm:run-state", coalesce: true),
        ApiChannel("ccm:dirs-exist", coalesce: true),
    ]

    public static let agentStatus: [ApiChannel] = [
        ApiChannel("ccm:agent-status-watch", coalesce: true),
        ApiChannel("ccm:cli-versions", coalesce: true),
    ]

    public static let bridge: [ApiChannel] = [
        ApiChannel("ccm:statusline-state", coalesce: true),
        ApiChannel("ccm:statusline-enable"),
        ApiChannel("ccm:hooks-state", coalesce: true),
        ApiChannel("ccm:hooks-set"),
    ]

    public static let claudeHooks: [ApiChannel] = [
        ApiChannel("ccm:hooks-list", coalesce: true),
        ApiChannel("ccm:hooks-toggle"),
        ApiChannel("ccm:hooks-test"),
    ]

    public static let p3: [ApiChannel] = shell + layouts + cmdhist + prompts + restore
    public static let p4: [ApiChannel] = agentStatus + bridge + claudeHooks
}
