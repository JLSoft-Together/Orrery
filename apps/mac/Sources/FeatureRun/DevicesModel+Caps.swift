import Foundation
import OrreryBridge

extension DevicesModel {
    static let toolProbes: [(DeviceTool, String)] = [
        (.capture, "ccm:dev-screencap"),
        (.uiTest, "ccm:dev-ui-read"),
        (.appData, "ccm:appdata-list"),
        (.perf, "ccm:perf-history"),
        (.files, "ccm:devfs-list"),
    ]
    static let apkSizeProbe = "ccm:dev-built-apk"

    nonisolated static func answers(_ r: Result<JSONValue, ChannelError>) -> Bool {
        switch r {
        case .success: true
        case .failure(let e): [AppError.invalid, .denied].contains(AppError(channel: e))
        }
    }

    func probeIfNeeded() async {
        let now = available
        if probedFor == now { return }
        probeTask?.cancel()
        probedFor = now
        let task = Task { await probeCapabilities() }
        probeTask = task
        await task.value
    }

    func probeCapabilities() async {
        guard available else {
            enabledTools = []
            apkSizeReady = false
            return
        }
        let hub = hub
        var found: Set<DeviceTool> = []
        await withTaskGroup(of: (DeviceTool?, Bool).self) { group in
            for (tool, channel) in Self.toolProbes {
                group.addTask { (tool, Self.answers(await hub.call(channel, []))) }
            }
            group.addTask { (nil, Self.answers(await hub.call(Self.apkSizeProbe, []))) }
            for await (tool, ok) in group {
                if let tool {
                    if ok { found.insert(tool) }
                } else {
                    if !Task.isCancelled { apkSizeReady = ok }
                }
            }
        }
        guard !Task.isCancelled else { return }
        enabledTools = found
    }
}
