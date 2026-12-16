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
}
