import Foundation

public enum AppearanceIndex {
    public static let entries: [SettingsEntry] = [
        SettingsEntry("mode", .appearance, "mist.settings.mode", "mode che do sang toi light dark system he thong"),
        SettingsEntry("customTheme", .appearance, "mist.custom.title", "custom theme tuy chinh mau accent glow tint"),
        SettingsEntry("randomPalette", .appearance, "mist.random.name", "random palette ngau nhien keep giu"),
        SettingsEntry("clearTerm", .appearance, "mist.settings.clearTerm", "terminal trong suot clear xoa nen"),
        SettingsEntry("density", .appearance, "themeV96.density.label", "density mat do compact comfy"),
        SettingsEntry("stars", .appearance, "mist.settings.stars", "stars sao galaxy"),
        SettingsEntry("starsPanels", .appearance, "themeV95.starsPanels", "stars panels sao trong panel"),
        SettingsEntry("footerSys", .appearance, "set.footerSys", "footer cpu ram he thong chan"),
    ]
}
