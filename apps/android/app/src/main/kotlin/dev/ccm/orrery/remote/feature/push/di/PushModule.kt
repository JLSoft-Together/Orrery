package dev.ccm.orrery.remote.feature.push.di

import android.content.Context
import android.text.format.DateFormat
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.lifecycle.compose.collectAsStateWithLifecycle
import androidx.lifecycle.viewmodel.compose.viewModel
import androidx.lifecycle.viewmodel.initializer
import androidx.lifecycle.viewmodel.viewModelFactory
import dev.ccm.orrery.remote.core.secret.SecureKv
import dev.ccm.orrery.remote.feature.push.api.PushEntry
import dev.ccm.orrery.remote.feature.push.data.AndroidPushNotifier
import dev.ccm.orrery.remote.feature.push.data.AndroidPushTexts
import dev.ccm.orrery.remote.feature.push.data.FirebasePushGateway
import dev.ccm.orrery.remote.feature.push.data.NotificationPermission
import dev.ccm.orrery.remote.feature.push.data.RemoteHostPush
import dev.ccm.orrery.remote.feature.push.domain.PushArrival
import dev.ccm.orrery.remote.feature.push.domain.PushKeys
import dev.ccm.orrery.remote.feature.push.domain.PushNotice
import dev.ccm.orrery.remote.feature.push.domain.STOPPED_KIND
import dev.ccm.orrery.remote.feature.push.domain.SealOpener
import dev.ccm.orrery.remote.feature.push.domain.pushLink
import dev.ccm.orrery.remote.feature.push.domain.pushNotice
import dev.ccm.orrery.remote.feature.push.domain.INSTALL_ACTION_ID
import dev.ccm.orrery.remote.feature.push.domain.pushTapData
import dev.ccm.orrery.remote.feature.push.domain.tapDataFor
import dev.ccm.orrery.remote.feature.push.engine.PushInbox
import dev.ccm.orrery.remote.feature.push.engine.PushService
import dev.ccm.orrery.remote.feature.push.engine.readPushedWaiting
import dev.ccm.orrery.remote.feature.push.engine.WaitingSink
import dev.ccm.orrery.remote.feature.push.ui.PausePrompt
import dev.ccm.orrery.remote.feature.push.ui.PushActions
import dev.ccm.orrery.remote.feature.push.ui.PushSettings
import dev.ccm.orrery.remote.feature.push.ui.PushViewModel
import dev.ccm.orrery.remote.remote.host.RemoteHost
import dev.ccm.orrery.remote.remote.machines.KeyStore
import dev.ccm.orrery.remote.remote.machines.MachineRepository
import java.util.Date
import java.util.Locale
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.launch

class PushModule(
    private val context: Context,
    private val kv: SecureKv,
    host: RemoteHost,
    machines: MachineRepository,
    keyStore: KeyStore,
    private val scope: CoroutineScope,
    now: () -> Long,
    private val ready: suspend () -> Unit,
    foreground: () -> Boolean,
    waiting: WaitingSink,
    private val opener: SealOpener,
    private val apkOffer: (String?, String?, Boolean) -> Boolean = { _, _, _ -> false },
    private val onKind: suspend (String) -> Unit = {},
    private val quietOf: suspend (String, Long) -> Boolean = { _, _ -> false },
) : PushEntry {
    private val texts = AndroidPushTexts(context)
    private val permission = NotificationPermission()
    val gateway = FirebasePushGateway(context) { permission.ask() }
    val notifier = AndroidPushNotifier(context) { texts }
    private val locale: () -> String = { Locale.getDefault().language }

    val service = PushService(gateway, kv, RemoteHostPush(host), scope, now, locale, waiting = waiting)

    private val keys = PushKeys(
        own = { keyStore.load().privateKey },
        machine = { id ->
            machines.load()
            machines.get(id)?.takeIf { !it.revoked && it.mkey.size == 32 }?.mkey
        },
        label = { id ->
            machines.load()
            val live = machines.all.filter { !it.revoked }
            if (live.size < 2) null else machines.get(id)?.takeIf { !it.revoked }?.displayName
        },
    )

    val inbox = PushInbox(
        kv = kv,
        keys = keys,
        opener = opener,
        texts = { texts },
        notifier = notifier,
        now = now,
        foreground = foreground,
        sessionOpen = service::sessionOpen,
        waiting = waiting,
        paused = { service.pause.check() },
        onKind = onKind,
        quietOf = quietOf,
    )

    fun start() {
        scope.launch {
            notifier.ensureChannels()
            service.init()
        }
    }

    override suspend fun onMessage(data: Map<String, String>, shown: Boolean) {
        ready()
        inbox.handle(PushArrival(data, shown))
    }

    override fun onNewToken(token: String) = gateway.onNewToken(token)

    override fun tapLink(payload: String?, action: String?): String? =
        pushTapData(payload)?.let { tapDataFor(it, action) }?.let(::pushLink)

    override fun attach(activity: ComponentActivity) = permission.attach(activity)

    private val linkFlow = MutableStateFlow<String?>(null)
    override val links: StateFlow<String?> = linkFlow.asStateFlow()

    override fun offerTap(payload: String?, action: String?) {
        pushTapData(payload)?.let { offerData(tapDataFor(it, action)) }
    }

    override fun offerData(data: Map<String, String>) {
        if (data["k"] == "apk") {
            val auto = data["a"] == INSTALL_ACTION_ID
            if (apkOffer(data["apk"], data["m"], auto)) return
            if (data["e"] != null) {
                scope.launch {
                    ready()
                    val notice = pushNotice(data, keys, opener, texts)
                    if (!apkOffer(notice.apk, notice.machine, auto)) pushLink(data)?.let { linkFlow.value = it }
                }
                return
            }
        }
        pushLink(data)?.let { linkFlow.value = it }
    }

    override fun consumeLink(link: String) {
        linkFlow.compareAndSet(link, null)
    }

    override fun showStopped(machine: String, pane: String) {
        scope.launch {
            runCatching {
                notifier.show(PushNotice(machine, STOPPED_KIND, texts.stoppedTitle, texts.stoppedBody, sealed = false, pane = pane))
            }
        }
    }

    override suspend fun pushedWaiting(now: Long): Map<String, Pair<Int, Long>> =
        readPushedWaiting(kv, now).mapValues { it.value.count to it.value.at }

    override fun onResume() {
        scope.launch { service.refreshPermission() }
    }

    private val pauseAsk = MutableStateFlow(false)

    override fun requestPause() {
        pauseAsk.value = true
    }

    @Composable
    override fun PausePromptHost() {
        val ask by pauseAsk.collectAsStateWithLifecycle()
        if (!ask) return
        val state by service.state.collectAsStateWithLifecycle()
        val format = remember { DateFormat.getTimeFormat(context) }
        PausePrompt(
            pausedLabel = state.pausedUntil?.let { format.format(Date(it)) },
            onPause = {
                pauseAsk.value = false
                scope.launch { service.pauseOneHour() }
            },
            onResume = {
                pauseAsk.value = false
                scope.launch { service.resumeNow() }
            },
            onDismiss = { pauseAsk.value = false },
        )
    }

    @Composable
    override fun SettingsSection(machineId: String) {
        val format = remember { DateFormat.getTimeFormat(context) }
        val vm: PushViewModel = viewModel(
            key = "push-$machineId",
            factory = viewModelFactory { initializer { PushViewModel(machineId, service) { format.format(Date(it)) } } },
        )
        val ui by vm.ui.collectAsStateWithLifecycle()
        val actions = remember(vm) {
            PushActions(vm::setEnabled, vm::setGroup, vm::setContent, vm::askPause, vm::pause, vm::cancelPause, vm::resume)
        }
        PushSettings(ui, actions)
    }
}
