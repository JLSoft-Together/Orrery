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
import dev.ccm.orrery.remote.core.secret.GatedSecureKv
import dev.ccm.orrery.remote.core.secret.KeystoreSecretKey
import dev.ccm.orrery.remote.core.secret.PrefsSecretBlobs
import dev.ccm.orrery.remote.core.secret.ReadyGate
import dev.ccm.orrery.remote.core.secret.SecretStore
import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.core.time.AppClock
import dev.ccm.orrery.remote.core.time.SystemClock
import dev.ccm.orrery.remote.feature.migration.di.MigrationModule
import dev.ccm.orrery.remote.feature.pairing.di.PairingModule
import dev.ccm.orrery.remote.remote.cache.CacheBlobStore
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
                appScope.launch { startHost() }
            },
        )
    }

    val connections: ConnectionModule by lazy { ConnectionModule(appContext, keyStore, machines, clock, io) }
    val machineCache: MachineCache by lazy { MachineCache(cacheBlobs) }
    val host: RemoteHost by lazy {
        RemoteHost(machines, machineCache, appScope, clock, { connections.connection(it) }, { connections.release(it) })
    }

    val pairing: PairingModule by lazy {
        PairingModule(connections.deps, io, onPaired = {
            host.start(it.id)
            lastMachine.write(it.id)
        })
    }

    private suspend fun startHost() {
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
