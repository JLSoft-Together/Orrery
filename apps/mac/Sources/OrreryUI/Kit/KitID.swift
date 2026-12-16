import SwiftUI

public enum KitID {
    public static func make(_ kind: String, _ name: String) -> String { "kit.\(kind).\(name)" }
    public static func part(_ kind: String, _ name: String, _ part: String) -> String { "kit.\(kind).\(name).\(part)" }
}

extension View {
    public func kitID(_ kind: String, _ name: String) -> some View {
        accessibilityIdentifier(KitID.make(kind, name))
    }

    public func kitID(_ kind: String, _ name: String, part: String) -> some View {
        accessibilityIdentifier(KitID.part(kind, name, part))
    }

    @ViewBuilder
    public func kitID(_ kind: String, _ name: String?) -> some View {
        if let name { accessibilityIdentifier(KitID.make(kind, name)) } else { self }
    }

    @ViewBuilder
    public func kitID(_ kind: String, _ name: String?, part: String) -> some View {
        if let name { accessibilityIdentifier(KitID.part(kind, name, part)) } else { self }
    }
}
