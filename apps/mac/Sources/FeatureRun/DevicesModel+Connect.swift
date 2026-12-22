import Foundation
import OrreryBridge
import OrreryUI

extension DevicesModel {
    public var autoConnect: Bool { snap.value?.autoConnect ?? false }

    public var remembered: [AdbDevice] {
        (snap.value?.devices ?? []).filter { !$0.online && $0.transport == "wifi" }
    }

    public var rememberedBusy: Bool {
        !remembered.isEmpty && remembered.allSatisfy { rowBusy.contains($0.id) }
    }

    public func dismissNote() { note = nil }

    public func isBusy(_ id: String) -> Bool { rowBusy.contains(id) }

    func message(_ r: DevResult) -> String { DevErrorText.message(code: r.error, detail: r.detail) }

    func pairWithCode(_ address: String, _ code: String) async {
        guard available, busy == nil else { return }
        busy = address
        note = nil
        pairedHint = false
        let r = await hub.call("ccm:dev-pair", DevicesDTO.pairArgs(address, code))
        busy = nil
        switch r {
        case .success(let v):
            let d = DevicesDTO.result(v)
            if d.ok {
                self.code = ""
                if d.detail == "paired" {
                    pairedHint = true
                } else {
                    self.address = ""
                    note = L.s("devices.ok")
                }
            } else {
                note = message(d)
            }
        case .failure(let e):
            note = e.detail.isEmpty ? L.s(e.key) : e.detail
        }
        await reload()
    }

    public func discover() async {
        guard available, !discovering else { return }
        discovering = true
        note = nil
        let r = await hub.call("ccm:dev-discover", [])
        discovering = false
        applyOutcome(r)
        await reload()
    }

    public func connectRemembered() async {
        await batch("ccm:dev-connect-many", remembered.map(\.id))
    }

    public func setAutoConnect(_ on: Bool) async {
        guard available else { return }
        let r = await hub.call("ccm:dev-auto-connect", DevicesDTO.autoConnectArgs(on))
        guard case .success(let v) = r else {
            applyOutcome(r)
            return
        }
        let d = DevicesDTO.result(v)
        if d.ok, var s = snap.value {
            s.autoConnect = on
            snap = .ready(s)
        } else {
            note = message(d)
        }
    }

    public func run(_ a: RowAction, _ id: String) async {
        guard available, !rowBusy.contains(id) else { return }
        switch a {
        case .toWifi: await rowCall("ccm:dev-to-wifi", DevicesDTO.idArgs(id), [id])
        case .disconnect: await rowCall("ccm:dev-disconnect", DevicesDTO.idsArgs([id]), [id])
        case .reconnect: await rowCall("ccm:dev-connect-many", DevicesDTO.idsArgs([id]), [id])
        case .forget: await rowCall("ccm:dev-remove", DevicesDTO.idsArgs([id]), [id])
        }
    }

    public func screenOn(_ id: String) async {
        guard available, !rowBusy.contains(id) else { return }
        rowBusy.insert(id)
        note = nil
        let r = await hub.call("ccm:dev-screen", [.string(id), .bool(true)])
        rowBusy.remove(id)
        if case .success(let v) = r, DevicesDTO.result(v).ok { note = nil } else { note = L.s("devices.screenOnFailed") }
        await reload()
    }

    public func tool(_ t: DeviceTool, _ row: DeviceRow) {
        onTool?(t, row)
    }

    func batch(_ channel: String, _ ids: [String]) async {
        guard available, !ids.isEmpty else { return }
        await rowCall(channel, DevicesDTO.idsArgs(ids), ids)
    }

    func rowCall(_ channel: String, _ args: [JSONValue], _ ids: [String]) async {
        rowBusy.formUnion(ids)
        note = nil
        let r = await hub.call(channel, args)
        rowBusy.subtract(ids)
        applyOutcome(r)
        await reload()
    }

    func applyOutcome(_ r: Result<JSONValue, ChannelError>) {
        switch r {
        case .success(let v):
            note = DevicesDTO.firstFailure(v).map(message)
        case .failure(let e):
            note = e.detail.isEmpty ? L.s(e.key) : e.detail
        }
    }

    public func startQr() async {
        guard available else { return }
        qrGen += 1
        let gen = qrGen
        qrOpen = true
        qrStarting = true
        qrError = nil
        await dropQr()
        let r = await hub.call("ccm:dev-qr-start", [])
        qrStarting = false
        let current = gen == qrGen && qrOpen
        switch r {
        case .success(let v):
            switch DevicesDTO.qrStart(v) {
            case .success(let s):
                if current { qr = s } else { _ = await hub.call("ccm:dev-qr-cancel", DevicesDTO.idArgs(s.id)) }
            case .failure(let d):
                if current, !DevErrorText.isIgnored(d.error) { qrError = message(d) }
            }
        case .failure(let e):
            if current { qrError = e.detail.isEmpty ? L.s(e.key) : e.detail }
        }
    }

    public func closeQr() async {
        qrGen += 1
        qrOpen = false
        qrStarting = false
        qrError = nil
        await dropQr()
    }

    func dropQr() async {
        guard let running = qr else { return }
        qr = nil
        _ = await hub.call("ccm:dev-qr-cancel", DevicesDTO.idArgs(running.id))
    }

    func applyQr(_ e: (id: String, status: QrStatus, detail: String?)) {
        guard var s = qr, s.id == e.id else { return }
        s.status = e.status
        s.detail = e.detail
        qr = s
    }
}
