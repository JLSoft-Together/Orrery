import Foundation
import OrreryBridge

public enum RunSheet {
    case config(RunConfigEditor)
    case imports(RunImportModel)
    case build(BuildCheckModel)
    case apk(ApkCompareModel)
    case check(ReleaseCheckModel)
    case release(ReleaseBuildModel)
    case emulators(EmulatorModel)
    case toolchain(ToolchainModel)
    case scripts(ScriptsModel)
    case libs(LibsModel)
    case env(EnvModel)
    case i18n(I18nModel)
    case shots(ShotsModel)
}

public enum RunSheetKind: Sendable, CaseIterable {
    case config, imports, build, apk, check, release, emulators, toolchain, scripts, libs, env, i18n, shots
}

extension RunModel {
    public var problemItems: [BuildProblem] {
        cwd.map { problemItems(under: $0) } ?? []
    }

    public func open(_ kind: RunSheetKind) {
        guard available, let root = cwd else { return }
        switch kind {
        case .config:
            let m = RunConfigEditor(hub: hub, root: root)
            m.onClose = { [weak self] in self?.sheet = nil }
            m.onChanged = { [weak self] in await self?.reloadConfigs() }
            sheet = .config(m)
            sheetTask = Task { await m.load(select: configId) }
        case .imports:
            let m = RunImportModel(hub: hub, root: root)
            m.onChanged = { [weak self] in await self?.reloadConfigs() }
            sheet = .imports(m)
            sheetTask = Task { await m.scan() }
        case .build:
            sheet = .build(BuildCheckModel(hub: hub, root: root))
        case .apk:
            sheet = .apk(ApkCompareModel(hub: hub))
        case .check:
            let m = ReleaseCheckModel(hub: hub, root: root)
            sheet = .check(m)
            sheetTask = Task { await m.run() }
        case .release:
            let m = releaseModel.map { $0.root == root ? $0 : ReleaseBuildModel(hub: hub, root: root) } ?? ReleaseBuildModel(hub: hub, root: root)
            releaseModel = m
            sheet = .release(m)
            sheetTask = Task { await m.load() }
        case .emulators:
            let m = EmulatorModel(hub: hub)
            m.onLaunched = { [weak self] in await self?.reloadDevices() }
            sheet = .emulators(m)
            sheetTask = Task { await m.load() }
        case .toolchain:
            let m = ToolchainModel(hub: hub, root: root, kind: selectedKind)
            sheet = .toolchain(m)
            sheetTask = Task { await m.load() }
        case .scripts:
            let m = ScriptsModel(hub: hub, root: root)
            sheet = .scripts(m)
            sheetTask = Task { await m.load() }
        case .libs:
            sheet = .libs(LibsModel(hub: hub, root: root, kind: selectedKind))
        case .env:
            let m = EnvModel(hub: hub, root: root)
            sheet = .env(m)
            sheetTask = Task { await m.load() }
        case .shots:
            let m = ShotsModel(hub: hub, root: root, config: (configs.value ?? []).first { $0.id == configId })
            sheet = .shots(m)
            sheetTask = Task { await m.load() }
        case .i18n:
            let m = I18nModel(hub: hub, root: root)
            sheet = .i18n(m)
            sheetTask = Task { await m.load() }
        }
    }

    public var selectedKind: String {
        (configs.value ?? []).first { $0.id == configId }?.type ?? "flutter"
    }

    public func closeSheet() {
        if case .shots(let m) = sheet { m.close() }
        sheet = nil
    }

    func reloadConfigs() async {
        guard let root = cwd else { return }
        let r = await hub.call("ccm:run-configs", RunDTO.rootArgs(root))
        guard cwd == root else { return }
        configs = Load.from(r, RunDTO.parseConfigs)
        if !(configs.value ?? []).contains(where: { $0.id == configId }) { configId = configs.value?.first?.id }
    }

    func reloadDevices() async {
        let root = cwd
        let r = await hub.call("ccm:run-devices", [])
        guard cwd == root else { return }
        devices = Load.from(r, RunDTO.parseDevices)
    }
}
