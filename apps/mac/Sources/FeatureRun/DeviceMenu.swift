import SwiftUI
import AppKit
import Observation
import OrreryBridge
import OrreryUI

@MainActor
@Observable
public final class DeviceMenuModel {
    public let devices: [BrowserDevice]
    public private(set) var device: String
    public private(set) var rotated: Bool
    public private(set) var zoom: Int
    public var url = ""
    public private(set) var openNote: BrowserLink.OpenResult?
    @ObservationIgnored let opener: (URL) -> Bool

    public init(devices: [BrowserDevice] = DevicesBridge.browserDevices(), device: String = "responsive", rotated: Bool = false, zoom: Int = 100, opener: @escaping (URL) -> Bool = { NSWorkspace.shared.open($0) }) {
        self.opener = opener
        self.devices = devices
        self.device = devices.contains { $0.id == device } ? device : "responsive"
        self.rotated = rotated
        self.zoom = zoom
    }

    public var canRotate: Bool { device != "responsive" }
    public var canZoomOut: Bool { zoom > DevicesBridge.zoomMin }
    public var canZoomIn: Bool { zoom < DevicesBridge.zoomMax }
    public var current: BrowserDevice? { devices.first { $0.id == device } }

    public func pick(_ id: String) {
        guard devices.contains(where: { $0.id == id }) else { return }
        device = id
    }

    public func toggleRotate() {
        if canRotate { rotated.toggle() }
    }

    @discardableResult
    public func openInBrowser() -> BrowserLink.OpenResult {
        let r = BrowserLink.open(url, opener: opener)
        openNote = r
        return r
    }

    public func zoomIn() { zoom = DevicesBridge.stepZoom(zoom, 1) }
    public func zoomOut() { zoom = DevicesBridge.stepZoom(zoom, -1) }
    public func zoomReset() { zoom = 100 }

    public func sizeText(_ d: BrowserDevice) -> String? {
        guard !d.isResponsive else { return nil }
        return rotated ? "\(d.height)×\(d.width)" : "\(d.width)×\(d.height)"
    }

    public static func icon(_ id: String) -> Icon {
        switch id {
        case "iphone": .device
        case "ipad": .tablet
        case "laptop": .laptop
        case "desktop": .hosts
        default: .openPane
        }
    }
}

public struct DeviceMenuView: View {
    @Bindable var model: DeviceMenuModel
    let close: () -> Void

    public init(model: DeviceMenuModel, close: @escaping () -> Void = {}) {
        self.model = model
        self.close = close
    }

    public var body: some View {
        PopoverCard(width: Size.deviceMenu, id: "device-menu") {
            VStack(alignment: .leading, spacing: Space.xxs) {
                KitText(L.s("workspace.browser.device"), .caption, tone: .tertiary)
                    .padding(.horizontal, Space.sm)
                    .padding(.vertical, Space.xs)
                ForEach(model.devices) { d in
                    entry(icon: DeviceMenuModel.icon(d.id), title: L.s("workspace.browser.devices.\(d.id)"), trailing: model.sizeText(d), on: d.id == model.device, id: "device-\(d.id)") {
                        model.pick(d.id)
                        close()
                    }
                }
                Hairline().padding(.vertical, Space.xs)
                entry(icon: .rotate, title: L.s("workspace.browser.rotate"), trailing: nil, on: model.rotated && model.canRotate, id: "device-rotate", disabled: !model.canRotate) { model.toggleRotate() }
                Hairline().padding(.vertical, Space.xs)
                zoomRow
                Hairline().padding(.vertical, Space.xs)
                browserRow
            }
            .padding(Space.xs)
        }
        .accessibilityLabel(L.s("workspace.browser.deviceMenu"))
    }

    private var browserRow: some View {
        VStack(alignment: .leading, spacing: Space.xs) {
            KitTextField(L.s("devices.menu.url"), text: $model.url, id: "device-menu-url") { _ = model.openInBrowser() }
            HStack(spacing: Space.sm) {
                KitButton(L.s("devices.menu.open"), icon: .openPane, variant: .primary, disabled: model.url.trimmingCharacters(in: .whitespaces).isEmpty, id: "device-menu-open") { _ = model.openInBrowser() }
                Spacer(minLength: 0)
            }
            switch model.openNote {
            case .invalid: KitText(L.s("devices.menu.invalid"), .caption, tone: .status(.error), lines: 2).kitID("status", "device-menu-note")
            case .failed: KitText(L.s("devices.menu.failed"), .caption, tone: .status(.error), lines: 2).kitID("status", "device-menu-note")
            default: KitText(L.s("devices.menu.hint"), .caption, tone: .tertiary, lines: 3)
            }
        }
        .padding(Space.sm)
    }

    private var zoomRow: some View {
        HStack(spacing: Space.xs) {
            KitText(L.s("workspace.browser.zoom"), .body).frame(maxWidth: .infinity, alignment: .leading)
            IconButton(.minus, label: L.s("workspace.browser.zoomOut"), id: "device-zoom-out") { model.zoomOut() }
                .disabled(!model.canZoomOut)
            Button { model.zoomReset() } label: {
                KitText("\(model.zoom)%", .mono, tone: .secondary).frame(minWidth: Size.zoomLabel)
            }
            .buttonStyle(.plain)
            .help(L.s("workspace.browser.zoomReset"))
            .accessibilityLabel("\(L.s("workspace.browser.zoomReset")) (\(model.zoom)%)")
            .kitID("button", "device-zoom-reset")
            IconButton(.plus, label: L.s("workspace.browser.zoomIn"), id: "device-zoom-in") { model.zoomIn() }
                .disabled(!model.canZoomIn)
        }
        .frame(height: Size.row)
        .padding(.horizontal, Space.sm)
        .accessibilityElement(children: .contain)
    }

    private func entry(icon: Icon, title: String, trailing: String?, on: Bool, id: String, disabled: Bool = false, action: @escaping () -> Void) -> some View {
        Button(action: action) {
            HStack(spacing: Space.sm) {
                KitIcon(icon, size: .md, tone: disabled ? .tertiary : .secondary)
                KitText(title, .body, tone: disabled ? .tertiary : .primary).frame(maxWidth: .infinity, alignment: .leading)
                if let trailing { KitText(trailing, .caption, tone: .tertiary) }
                if on { KitIcon(.check, size: .md, tone: .accent) }
            }
            .frame(height: Size.row)
            .padding(.horizontal, Space.sm)
            .contentShape(Rectangle())
        }
        .buttonStyle(.plain)
        .disabled(disabled)
        .accessibilityLabel(title)
        .accessibilityAddTraits(on ? .isSelected : [])
        .kitID("button", id)
    }
}
