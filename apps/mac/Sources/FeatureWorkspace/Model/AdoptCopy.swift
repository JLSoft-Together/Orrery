import Foundation
import OrreryBridge
import OrreryUI

public enum AdoptCopy {
    public static func title(_ plan: AdoptPlan, name: String) -> String {
        plan == .idle || plan == .gone ? L.f(plan.titleKey, name) : L.s(plan.titleKey)
    }

    public static func body(_ plan: AdoptPlan, fresh: Bool) -> String {
        fresh ? L.s(plan.bodyKey) + "\n\n" + L.s("adopt.fresh") : L.s(plan.bodyKey)
    }

    public static func confirm(_ plan: AdoptPlan) -> String { L.s(plan.confirmKey) }

    public static func banner(_ flow: AdoptFlow, name: String) -> String { L.f(flow.bannerKey, name) }

    public static func failed(name: String, code: String) -> String {
        L.f("adopt.failed", name, L.s(AdoptChannel.reasonKey(code)))
    }
}
