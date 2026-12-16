import Foundation

public enum E2ERole {
    public static let closed: Set<String> = [
        "window", "dialog", "button", "textfield", "checkbox", "switch", "tab", "list", "row", "tree", "treeitem", "menu",
        "menuitem", "text", "image", "terminal", "editor", "chart", "webview", "scroll",
    ]

    public static let interactive: Set<String> = ["button", "textfield", "checkbox", "switch", "tab", "row", "menuitem", "treeitem"]

    static let byAX: [String: String] = [
        "AXButton": "button", "AXPopUpButton": "button", "AXMenuButton": "button", "AXDisclosureTriangle": "button", "AXLink": "button",
        "AXTextField": "textfield", "AXTextArea": "textfield", "AXSearchField": "textfield", "AXComboBox": "textfield",
        "AXCheckBox": "checkbox", "AXRadioButton": "tab", "AXTab": "tab",
        "AXList": "list", "AXTable": "list", "AXCollection": "list", "AXOutline": "tree", "AXRow": "row",
        "AXMenu": "menu", "AXMenuBar": "menu", "AXMenuItem": "menuitem", "AXMenuBarItem": "menuitem",
        "AXStaticText": "text", "AXImage": "image", "AXScrollArea": "scroll", "AXWindow": "window",
        "AXSheet": "dialog", "AXDialog": "dialog", "AXWebArea": "webview",
    ]

    static let byKind: [String: String] = [
        "button": "button", "chip": "button", "link": "button", "input": "textfield", "textarea": "textfield", "toggle": "switch",
        "segmented": "tab", "tabstrip": "tab", "list": "list", "row": "row", "tree": "tree", "dialog": "dialog", "sheet": "dialog",
        "menu": "menu", "chart": "chart", "sparkline": "chart", "gauge": "chart", "heatmap": "chart", "terminal": "terminal",
        "editor": "editor", "code": "editor", "webview": "webview", "image": "image", "select": "button", "stepper": "button",
    ]

    static let kindOverrides: Set<String> = ["chart", "sparkline", "gauge", "heatmap", "terminal", "editor", "code", "webview"]

    public static func kind(of id: String) -> String? {
        let parts = id.split(separator: ".", omittingEmptySubsequences: false)
        guard parts.count >= 3, parts[0] == "kit" else { return nil }
        return String(parts[1])
    }

    public static func map(axRole: String, subrole: String, id: String) -> String? {
        let kind = kind(of: id)
        if let kind, kindOverrides.contains(kind), let r = byKind[kind] { return r }
        if axRole == "AXCheckBox", subrole == "AXSwitch" { return "switch" }
        if let r = byAX[axRole] { return r }
        guard !id.isEmpty else { return nil }
        if let kind, let r = byKind[kind] { return r }
        return "text"
    }
}
