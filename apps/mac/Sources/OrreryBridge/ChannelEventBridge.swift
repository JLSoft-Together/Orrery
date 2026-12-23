import Foundation
@preconcurrency import OrreryFFI

public final class ChannelEventBridge: ChannelEventCallback {
    public static let updateEvent = "ccm:update-event"
    public static let runEvent = "ccm:run-event"
    public static let diskProgressEvent = "ccm:diskmap-progress"
    public static let diskDoneEvent = "ccm:diskmap-done"
    public static let previewChangedEvent = "ccm:preview-changed"
    public static let editorSaveAllEvent = "ccm:editor-save-all"
    public static let editorDraftFlushEvent = "ccm:editor-draft-flush"
    public static let githubEvent = "ccm:gh-event"
    public static let layoutEvent = "ccm:layout-event"
    public static let flutterEvent = "ccm:fwp-state"
    public static let phoneEvent = "ccm:phone-event"
    public static let setupEvents = ["ccm:accounts-login", "ccm:accounts-changed", "ccm:telegram-event", "ccm:remote-changed"]
    public static let diskToolEvents = [
        "ccm:diskclean-progress", "ccm:diskmap-dupes-progress", "ccm:diskmap-dupes-done", "ccm:diskmove-progress", "ccm:diskmap-snap-new", "ccm:diskmap-schedule",
        "ccm:agentdata-event", "ccm:organize-changed",
    ]
    public static let forwarded = [
        updateEvent, runEvent, diskProgressEvent, diskDoneEvent, previewChangedEvent, editorSaveAllEvent, editorDraftFlushEvent, githubEvent, layoutEvent, flutterEvent, phoneEvent, AdoptChannel.event,
    ] + setupEvents + diskToolEvents

    private let deliver: @MainActor @Sendable (ChannelEvent) -> Void

    public init(deliver: @escaping @MainActor @Sendable (ChannelEvent) -> Void) {
        self.deliver = deliver
    }

    public func onEvent(name: String, payloadJson: String) {
        let event = ChannelEvent(name: name, payload: JSONValue.parse(payloadJson) ?? .null)
        MainHop.post { [deliver] in deliver(event) }
    }
}

public extension CoreHost {
    func forwardChannelEvents(_ names: [String], to deliver: @escaping @MainActor @Sendable (ChannelEvent) -> Void) {
        handle.channelEventsListen(names: names, cb: ChannelEventBridge(deliver: deliver))
    }

    func stopChannelEvents() {
        handle.channelEventsClear()
    }
}
