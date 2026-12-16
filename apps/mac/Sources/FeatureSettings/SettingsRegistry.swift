import Foundation
import OrreryBridge
import OrreryUI

public enum SettingsPage: String, Sendable, CaseIterable, Identifiable {
    case general, appearance, workspace, notify, remote, devices, accounts, integrations, data, about, shortcuts

    public static let help = SettingsPage.about

    public var id: String { rawValue }

    public var icon: Icon {
        switch self {
        case .general: .settings
        case .appearance: .theme
        case .workspace: .workspace
        case .notify: .notifications
        case .remote: .phone
        case .devices: .device
        case .accounts: .account
        case .integrations: .integrations
        case .data: .data
        case .about: .info
        case .shortcuts: .keyboard
        }
    }

    public var titleKey: String {
        switch self {
        case .general: "settings.page.general"
        case .appearance: "set.page.appearance"
        case .workspace: "set.page.workspace"
        case .notify: "set.page.notify"
        case .remote: "set.page.remote"
        case .devices: "set.page.devices"
        case .accounts: "settings.page.accounts"
        case .integrations: "set.page.integrations"
        case .data: "set.page.data"
        case .about: "settings.page.help"
        case .shortcuts: "settings.page.shortcuts"
        }
    }

    static let aliases: [String: SettingsPage] = [
        "help": .about, "editor": .workspace, "telegram": .notify, "reminders": .notify,
        "phone": .remote, "github": .integrations, "deepseek": .integrations,
        "access": .data, "disk": .data, "backup": .data,
    ]

    public static func parse(_ raw: String) -> SettingsPage? {
        SettingsPage(rawValue: raw) ?? aliases[raw]
    }
}

public struct SettingsEntry: Sendable, Equatable, Identifiable {
    public let id: String
    public let page: SettingsPage
    public let labelKey: String
    public let words: String

    public init(_ id: String, _ page: SettingsPage, _ labelKey: String, _ words: String) {
        self.id = id
        self.page = page
        self.labelKey = labelKey
        self.words = words
    }
}

public enum SettingsRegistry {
    public static let index: [SettingsEntry] = [
        SettingsEntry("language", .general, "settings.language", "language ngon ngu locale tieng viet english"),
        SettingsEntry("loginItem", .general, "set.general.login", "login startup khoi dong cung he dieu hanh"),
        SettingsEntry("awake", .general, "set.general.awake", "awake sleep thuc ngu keep"),
        SettingsEntry("theme", .appearance, "settings.theme", "theme giao dien mau dark light"),
        SettingsEntry("termFont", .appearance, "settings.fontSize", "font chu terminal size co chu"),
        SettingsEntry("motion", .appearance, "settings.motion", "motion chuyen dong animation reduced off full"),
        SettingsEntry("zoom", .appearance, "settings.zoom", "zoom phong to thu nho scale"),
        SettingsEntry("uiFont", .appearance, "settings.uiFont", "font giao dien interface chu ui"),
        SettingsEntry("codeFont", .appearance, "settings.codeFont", "font code mono terminal"),
        SettingsEntry("defaultAgent", .workspace, "settings.agent", "agent claude codex shell mac dinh default"),
        SettingsEntry("notifications", .notify, "settings.notify", "notification thong bao"),
        SettingsEntry("clashToast", .notify, "set.notify.clash", "clash trung file toast"),
        SettingsEntry("queueAutoFill", .notify, "set.workspace.queueAuto", "queue hang doi auto fill prompt"),
        SettingsEntry("telegram", .notify, "set.tele.title", "telegram bot tin nhan"),
        SettingsEntry("phone", .notify, "set.notify.phone", "phone dien thoai ntfy discord push"),
        SettingsEntry("remote", .remote, "set.remote.enable", "remote dien thoai phone ghep pair"),
        SettingsEntry("remoteDevices", .remote, "set.remote.devices", "thu hoi revoke phone thiet bi vai tro role"),
        SettingsEntry("devices", .devices, "set.devices.adb", "adb android thiet bi device emulator"),
        SettingsEntry("accounts", .accounts, "settings.page.accounts", "account tai khoan dang nhap login claude codex"),
        SettingsEntry("github", .integrations, "set.int.github", "github token tai khoan"),
        SettingsEntry("deepseek", .integrations, "set.int.deepseek", "deepseek cli"),
        SettingsEntry("capture", .data, "set.int.capture", "capture chup anh screenshot thu muc"),
        SettingsEntry("backup", .data, "set.data.backup", "backup sao luu xuat export"),
        SettingsEntry("agentData", .data, "set.data.agent", "agent data du lieu claude codex"),
        SettingsEntry("update", .data, "set.about.update", "update cap nhat ban moi"),
        SettingsEntry("disk", .data, "set.data.disk", "disk o dia dung luong"),
        SettingsEntry("version", .about, "settings.about.version", "version phien ban build"),
        SettingsEntry("shortcuts", .shortcuts, "settings.page.shortcuts", "shortcut phim tat keyboard"),
    ] + PrefIndex.entries + AppearanceIndex.entries

    public static func fold(_ s: String) -> String {
        s.folding(options: [.diacriticInsensitive, .caseInsensitive, .widthInsensitive], locale: nil)
            .replacingOccurrences(of: "đ", with: "d")
            .replacingOccurrences(of: "Đ", with: "d")
            .lowercased()
    }

    public static func matches(_ foldedQuery: String, _ foldedHay: String) -> Bool {
        foldedQuery.split(whereSeparator: \.isWhitespace).allSatisfy { foldedHay.contains($0) }
    }

    public static func search(_ query: String, label: (String) -> String) -> [SettingsEntry] {
        let q = fold(query.trimmingCharacters(in: .whitespacesAndNewlines))
        guard !q.isEmpty else { return [] }
        return index.filter { e in
            matches(q, fold("\(label(e.labelKey)) \(e.words) \(e.page.rawValue)"))
        }
    }
}
