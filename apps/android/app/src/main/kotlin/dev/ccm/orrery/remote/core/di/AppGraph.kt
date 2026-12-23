package dev.ccm.orrery.remote.core.di

import android.content.Context
import androidx.datastore.core.handlers.ReplaceFileCorruptionHandler
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.emptyPreferences
import androidx.datastore.preferences.preferencesDataStoreFile
import androidx.lifecycle.ProcessLifecycleOwner
import dev.ccm.orrery.ffi.generateStaticKey
import dev.ccm.orrery.remote.BuildConfig
import dev.ccm.orrery.remote.core.bootstrap.BootCaps
import dev.ccm.orrery.remote.core.bootstrap.BootErrorRouter
import dev.ccm.orrery.remote.core.bootstrap.BootRunner
import dev.ccm.orrery.remote.core.bootstrap.BootStep
import dev.ccm.orrery.remote.core.crash.CrashGuard
import dev.ccm.orrery.remote.core.db.OrreryDb
import dev.ccm.orrery.remote.core.db.RoomCacheBlobStore
import dev.ccm.orrery.remote.core.lifecycle.AppForeground
import dev.ccm.orrery.remote.core.prefs.AppPrefs
import dev.ccm.orrery.remote.core.secret.AesGcmSecretCipher
import dev.ccm.orrery.remote.core.draft.ChatDrafts
import dev.ccm.orrery.remote.core.secret.GatedSecureKv
import dev.ccm.orrery.remote.core.secret.KeystoreSecretKey
import dev.ccm.orrery.remote.core.secret.PrefsSecretBlobs
import dev.ccm.orrery.remote.core.secret.ReadyGate
import dev.ccm.orrery.remote.core.secret.SecretStore
import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.core.time.SystemClock
import dev.ccm.orrery.remote.feature.chat.di.ChatModule
import dev.ccm.orrery.remote.feature.checklist.di.ChecklistModule
import dev.ccm.orrery.remote.feature.clip.di.ClipModule
import dev.ccm.orrery.remote.feature.media.di.MediaModule
import dev.ccm.orrery.remote.feature.media.domain.MediaPrefs
import dev.ccm.orrery.remote.feature.prompts.di.PromptsModule
import dev.ccm.orrery.remote.feature.outbox.data.RemoteOutboxSource
import dev.ccm.orrery.remote.feature.outbox.data.RoomOutboxStore
import dev.ccm.orrery.remote.feature.outbox.di.OutboxModule
import dev.ccm.orrery.remote.feature.quickcmd.data.AppPrefsQuickPins
import dev.ccm.orrery.remote.feature.quickcmd.di.QuickCmdModule
import dev.ccm.orrery.remote.feature.deeplink.di.DeepLinkModule
import dev.ccm.orrery.remote.feature.deeplink.di.GraphLinkPort
import dev.ccm.orrery.remote.feature.drafts.di.DraftsModule
import dev.ccm.orrery.remote.feature.away.data.FileAwayStore
import dev.ccm.orrery.remote.feature.away.di.AwayModule
import dev.ccm.orrery.remote.feature.inbox.di.InboxModule
import dev.ccm.orrery.remote.feature.needsyou.di.NeedsYouModule
import dev.ccm.orrery.remote.feature.update.di.UpdateModule
import dev.ccm.orrery.remote.feature.sleep.di.SleepModule
import dev.ccm.orrery.remote.feature.sleep.domain.WaitingCount
import dev.ccm.orrery.remote.feature.share.di.ShareModule
import dev.ccm.orrery.remote.feature.testdev.di.TestDevModule
import dev.ccm.orrery.remote.feature.testdev.api.ActionAuth
import dev.ccm.orrery.remote.feature.lock.di.LockModule
import dev.ccm.orrery.remote.feature.push.di.PushModule
import dev.ccm.orrery.remote.feature.push.domain.SealOpener
import dev.ccm.orrery.remote.feature.push.engine.WaitingSink
import dev.ccm.orrery.remote.feature.notify.di.NotifyModule
import dev.ccm.orrery.remote.feature.apkinstall.di.ApkInstallModule
import dev.ccm.orrery.remote.feature.actions.api.DangerAsk
import dev.ccm.orrery.remote.feature.settings.api.SettingsExtras
import dev.ccm.orrery.remote.remote.command.AuthOutcome
import dev.ccm.orrery.remote.feature.machinestate.di.MachineStateModule
import dev.ccm.orrery.remote.feature.pipeline.di.PipelineModule
import dev.ccm.orrery.remote.feature.queue.di.QueueModule
import dev.ccm.orrery.remote.feature.viewers.di.ViewersModule
import dev.ccm.orrery.remote.feature.home.di.HomeModule
import dev.ccm.orrery.remote.feature.migration.di.MigrationModule
import dev.ccm.orrery.remote.feature.monitor.api.MonitorEntry
import dev.ccm.orrery.remote.feature.monitor.di.MonitorModule
import dev.ccm.orrery.remote.core.prefs.FileViewPrefsStore
import dev.ccm.orrery.remote.core.prefs.ViewPrefsRepository
import dev.ccm.orrery.remote.feature.pairing.data.AndroidNotifyAsk
import dev.ccm.orrery.remote.feature.pairing.di.PairingModule
import dev.ccm.orrery.remote.feature.terminal.di.TerminalModule
import dev.ccm.orrery.remote.feature.settings.di.SettingsModule
import dev.ccm.orrery.remote.feature.workspace.di.WorkspaceModule
import dev.ccm.orrery.remote.remote.cache.CacheBlobStore
import dev.ccm.orrery.remote.remote.command.HostCommands
import dev.ccm.orrery.remote.remote.command.JsonFetch
import dev.ccm.orrery.remote.remote.command.RemoteFetch
import dev.ccm.orrery.remote.remote.cache.MachineCache
import dev.ccm.orrery.remote.remote.connection.ConnectionModule
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.launchMachineId
import kotlinx.coroutines.launch
import dev.ccm.orrery.remote.remote.ffi.RemoteFfi
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.LastMachineStore
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import java.io.File
import kotlinx.coroutines.CoroutineDispatcher
import kotlinx.coroutines.CoroutineExceptionHandler
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.StateFlow

class AppGraph(context: Context) {
    val appContext: Context = context.applicationContext
    val io: CoroutineDispatcher = Dispatchers.IO
    val clock: AppClock = SystemClock
    val errors: BootErrorRouter = BootErrorRouter.logging()
    val appScope: CoroutineScope = CoroutineScope(
        SupervisorJob() + Dispatchers.Default + CoroutineExceptionHandler { _, e -> errors.onCoroutine(e) },
    )
    val ffi: RemoteFfi by lazy { RemoteFfi() }

    private val ready = ReadyGate()

    val secretStore: SecretStore by lazy {
        SecretStore(
            cipher = AesGcmSecretCipher(KeystoreSecretKey()::get),
            blobs = PrefsSecretBlobs { appContext.getSharedPreferences(PrefsSecretBlobs.FILE, Context.MODE_PRIVATE) },
            io = io,
        )
    }
    val secureKv: SecureKv by lazy { GatedSecureKv(secretStore) { ready.await() } }
    val prefs: AppPrefs by lazy {
        AppPrefs(
            PreferenceDataStoreFactory.create(
                corruptionHandler = ReplaceFileCorruptionHandler { emptyPreferences() },
                scope = CoroutineScope(io + SupervisorJob()),
            ) { appContext.preferencesDataStoreFile(AppPrefs.FILE) },
        )
    }
    val db: OrreryDb by lazy { OrreryDb.open(appContext) }
    val cacheBlobs: CacheBlobStore by lazy { RoomCacheBlobStore({ db.machineCache() }, clock) }
    val machines: MachineRepository by lazy { MachineRepository(appContext.filesDir, secureKv) }
    val keyStore: KeyStore by lazy { KeyStore(secureKv, { generateStaticKey() }) }
    val lastMachine: LastMachineStore by lazy { LastMachineStore(secureKv) }
    private val foregroundTracker = AppForeground(ProcessLifecycleOwner.get().lifecycle)
    val foreground: StateFlow<Boolean> = foregroundTracker.flow
    val crash: CrashGuard by lazy {
        CrashGuard(File(File(appContext.filesDir, CrashGuard.DIR), CrashGuard.FILE), BuildConfig.VERSION_NAME, clock::nowMillis, errors::onUncaught)
    }
    val migration: MigrationModule by lazy { MigrationModule.create(appContext, secretStore, clock, io) }
    val boot: BootRunner = BootRunner(appScope) {
        listOf(
            BootStep("migration", BootCaps.migration) {
                val outcome = migration.ensure()
                check(!outcome.blocksBoot) { "migration pending" }
                ready.open()
            },
            BootStep("host", BootCaps.host) {
                host.init()
                lock.load()
                host.setLocked(lock.hostLocked.value)
                appScope.launch { startHost() }
            },
        )
    }

    val connections: ConnectionModule by lazy { ConnectionModule(appContext, keyStore, machines, clock, io) }
    val machineCache: MachineCache by lazy { MachineCache(cacheBlobs) }
    val terminal: TerminalModule by lazy { TerminalModule({ host.bundle(it) }, appScope, { HostCommands(host).of(it) }) }
    val host: RemoteHost by lazy {
        RemoteHost(machines, machineCache, appScope, clock, { connections.connection(it) }, { connections.release(it) }, ptyFactory = terminal.ptyFactory)
    }

    val pairing: PairingModule by lazy {
        PairingModule(connections.deps, io, onPaired = {
            host.start(it.id)
            lastMachine.write(it.id)
        }, notifyAsk = AndroidNotifyAsk(appContext))
    }

    val viewPrefs: ViewPrefsRepository by lazy { ViewPrefsRepository(FileViewPrefsStore(appContext.filesDir, io), appScope) }
    val monitor: MonitorEntry by lazy { MonitorModule(host, viewPrefs) }

    val home: HomeModule by lazy { HomeModule(host, machines, lastMachine) }
    val workspace: WorkspaceModule by lazy { WorkspaceModule(host, machines, viewPrefs, appContext, io) }
    val chat: ChatModule by lazy { ChatModule(host, machines, appScope) }
    val queue: QueueModule by lazy { QueueModule(host, machines) }
    private val jsonFetch: JsonFetch by lazy { RemoteFetch(host) }
    val machineState: MachineStateModule by lazy { MachineStateModule(host, machines, jsonFetch) }
    val pipeline: PipelineModule by lazy { PipelineModule(host, machines, jsonFetch) }
    val chatDrafts: ChatDrafts by lazy { ChatDrafts() }
    val viewers: ViewersModule by lazy { ViewersModule(host, appScope, secureKv, chatDrafts) }
    val prompts: PromptsModule by lazy { PromptsModule(host, machines) }
    val outbox: OutboxModule by lazy { OutboxModule(RoomOutboxStore { db.outbox() }, RemoteOutboxSource(host), appScope, clock::nowMillis) }
    val quickcmd: QuickCmdModule by lazy { QuickCmdModule(prompts.source, AppPrefsQuickPins(prefs, appScope)) }
    val settings: SettingsModule by lazy {
        SettingsModule(host, machines, viewPrefs, prefs, appContext, SettingsExtras(security = { lock.SettingsSection() }, push = { push.SettingsSection(it) }, sleep = { sleep.Tile() }, update = { update.Tile() }))
    }
    val media: MediaModule by lazy { MediaModule(host, machines, appContext, io, MediaPrefs(secureKv)) }
    val drafts: DraftsModule by lazy { DraftsModule({ db.chatDrafts() }, appScope, clock) }
    val apkInstall: ApkInstallModule by lazy { ApkInstallModule(appContext, host, appScope) }
    val notify: NotifyModule by lazy { NotifyModule(appContext) }
    private val waitingSink: WaitingSink = object : WaitingSink {
        override suspend fun apply(count: Int, labels: List<String>, at: Long) {
            notify.applyWaiting(count, labels, at)
            needsYou.setBadge(count)
        }

        override suspend fun setPausedUntil(until: Long?) = notify.setPausedUntil(until)
    }
    val push: PushModule by lazy {
        PushModule(
            appContext, secureKv, host, machines, keyStore,
            appScope, clock::nowMillis, { ready.await() }, { foreground.value }, waitingSink,
            opener = SealOpener { p, d, m, k, s -> ffi.openPush(p, d, m, k, s) },
            apkOffer = { raw, machine, auto -> apkInstall.offer(raw, machine, auto) },
            onKind = { sleep.note(it) },
            quietOf = { kind, at -> sleep.isQuiet(kind, at) },
        )
    }
    val lock: LockModule by lazy { LockModule(secureKv, clock, context = appContext) }
    val testDev: TestDevModule by lazy { TestDevModule(host, ActionAuth { lock.authorizeNow() }) }
    val dangerAuth: suspend (DangerAsk) -> AuthOutcome = { lock.confirm() }
    val share: ShareModule by lazy { ShareModule(host, machines, appScope, media, chatDrafts) }
    val deepLink: DeepLinkModule by lazy {
        DeepLinkModule(GraphLinkPort(host, machines, home.switcher) { push }, clock::nowMillis, lock::lockIfExpired)
    }
    val update: UpdateModule by lazy { UpdateModule(secureKv, appContext, BuildConfig.VERSION_NAME, clock::nowMillis, { apkInstall }) }
    val needsYou: NeedsYouModule by lazy { NeedsYouModule(host, appContext, inbox, appScope) { now -> push.pushedWaiting(now) } }
    val inbox: InboxModule by lazy { InboxModule(host, machines, clock::nowMillis) }
    val away: AwayModule by lazy { AwayModule(host, FileAwayStore(appContext.filesDir, io), appScope, clock::nowMillis) }
    val sleep: SleepModule by lazy {
        SleepModule(secureKv, appContext, clock::nowMillis, { now -> push.pushedWaiting(now).mapValues { WaitingCount(it.value.first, it.value.second) } })
    }
    val clip: ClipModule by lazy { ClipModule(host, appContext) }
    val checklist: ChecklistModule by lazy { ChecklistModule(host, machines) }

    private suspend fun startHost() {
        outbox.start()
        push.start()
        apkInstall.sweep()
        appScope.launch {
            push.links.collect { link ->
                if (link == null) return@collect
                deepLink.inbox.offerRaw(link)
                push.consumeLink(link)
            }
        }
        appScope.launch { lock.hostLocked.collect { host.setLocked(it) } }
        appScope.launch(Dispatchers.Main.immediate) { foreground.collect { lock.onForeground(it) } }
        away.start()
        needsYou.start()
        appScope.launch { update.checkOnLaunch() }
        appScope.launch { foreground.collect { away.onForeground(it); if (it) sleep.sync() } }
        val last = lastMachine.read()
        host.startAll(setOfNotNull(launchMachineId(machines.all, last) ?: machines.all.firstOrNull { !it.revoked }?.id))
        foreground.collect { host.setForeground(it) }
    }

    val isReady: Boolean
        get() = ready.isOpen

    suspend fun awaitReady() = ready.await()

    fun start() {
        crash.install()
        boot.start()
    }
}
