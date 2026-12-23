import Foundation
import Observation
import OrreryBridge

@MainActor
@Observable
public final class AdoptController {
    public internal(set) var state = AdoptState()
    @ObservationIgnored var starting: Set<String> = []
    @ObservationIgnored var latestAsk = 0
    @ObservationIgnored var listener: UUID?
    @ObservationIgnored var synced = false
    @ObservationIgnored var syncing = false

    init() {}
}
