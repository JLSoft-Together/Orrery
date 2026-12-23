import AppKit
import OrreryBridge
@preconcurrency import OrreryFFI

@MainActor
public final class LinkIntake: NSObject {
    private var queue = LinkQueue()
    private var deliver: (@MainActor (String) -> Bool)?
    private var installed = false

    public override init() {
        super.init()
    }

    public func install() {
        guard !installed else { return }
        installed = true
        NSAppleEventManager.shared().setEventHandler(self, andSelector: #selector(handle(_:reply:)), forEventClass: AEEventClass(kInternetEventClass), andEventID: AEEventID(kAEGetURL))
    }

    @objc func handle(_ event: NSAppleEventDescriptor, reply: NSAppleEventDescriptor) {
        guard let raw = event.paramDescriptor(forKeyword: AEKeyword(keyDirectObject))?.stringValue else { return }
        receive(raw)
    }

    public func receive(_ raw: String) {
        guard LinkRouter.route(raw) != nil else {
            CoreLog.line("warn", "link dropped")
            return
        }
        guard let ready = queue.offer(raw) else { return }
        send(ready)
    }

    func launchArgs(_ args: [String]) -> [String] {
        args + queue.waiting
    }

    func late(_ wait: @MainActor () -> Void = LinkIntake.readEvents) -> [String] {
        queue.handedOver()
        wait()
        return queue.waiting
    }

    static func readEvents() {
        let until = Date().addingTimeInterval(0.3)
        while let event = NSApp?.nextEvent(matching: .any, until: until, inMode: .default, dequeue: true) {
            NSApp.sendEvent(event)
            if Date() >= until { return }
        }
    }

    public func attach(_ deliver: @escaping @MainActor (String) -> Bool) {
        self.deliver = deliver
        queue.markReady().forEach(send)
    }

    private func send(_ raw: String) {
        if deliver?(raw) != true { CoreLog.line("warn", "link refused by core") }
    }
}
