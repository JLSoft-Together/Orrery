<script setup lang="ts">
import { inject } from 'vue'
import { useI18n } from 'vue-i18n'
import { BellRing, Ellipsis, FolderTree, LayoutTemplate, PanelLeft, PanelRight, Play, Plus, X } from 'lucide-vue-next'
import { pinLeaving, retireOverlay } from '../../../../core/lib/motion'
import { isMac } from '../../../../core/lib/platform'
import { statusMeta } from '../../../../core/lib/status'
import StatusIcon from '../../../../core/components/StatusIcon.vue'
import { shortcutText } from '../../../shortcuts/lib/shortcuts'
import { folderName } from '../../../rail/lib/sidebarRows'
import InboxChip from '../../../click-menu/components/InboxChip.vue'
import LayoutMenu from '../../../next/components/canvas/LayoutMenu.vue'
import { hasLayouts, hasScripts } from '../../lib/projects'
import { WS_VIEW } from '../../composables/view/useWorkspaceView'
import LaunchPicker from '../LaunchPicker.vue'
import PaneIcon from '../PaneIcon.vue'
import StageSeg from '../stage/StageSeg.vue'
import TabRenameInput from '../TabRenameInput.vue'
import { tabSignalWordKey } from '../../lib/tabSignals'
import { FLASH_CLASS } from './useTabFlashRename'

const MENU_ROW =
  'group/row flex h-8 w-full min-w-0 cursor-pointer items-center gap-2 rounded-inner px-2 text-left text-sm text-ink hover:bg-fill focus-visible:bg-accent focus-visible:text-on-accent focus-visible:outline-none'

const { t } = useI18n()
const {
  workspace,
  isNext,
  focusOn,
  sidebarOpen,
  toggleSidebar,
  tabRow,
  tabStrip,
  plusWrap,
  paneBar,
  dropToStrip,
  dropCaret,
  dragSource,
  dragSpring,
  stripFade,
  onStripWheel,
  measureFade,
  tabPill,
  pillReady,
  tabAgentClass,
  onTabLeave,
  shownTabs,
  shownTabKeys,
  groupStartKeys,
  hiddenTabs,
  hiddenNeeds,
  onTabContext,
  openTabMenuFromKey,
  tabTone,
  tabFlash,
  labelFlash,
  tabProjectName,
  renaming,
  renameWidth,
  tabName,
  onRenameDone,
  tabTip,
  tabAria,
  onTabClick,
  startRename,
  onTabKey,
  tabMono,
  tabSig,
  tabPrimary,
  closeTab,
  openOverflow,
  onStripDblClick,
  menuOpen,
  menuTrigger,
  menu,
  menuPicker,
  menuAlignRight,
  splitTarget,
  closeMenu,
  onFocusOut,
  onPlusClick,
  contextCwd,
  resumeInto,
  launch,
  openBrowserTab,
  openFileTab,
  openChangesTab,
  openLogTab,
  activeProject,
  openScriptsForActive,
  showLayouts,
  nextLayout,
  explorerOn,
  onExplorerToggle,
  stageOn,
  stageShown,
  stageSingle,
  announce,
} = inject(WS_VIEW)!
const { presetDisabled, currentPreset } = nextLayout
</script>

<template>
<div v-if="workspace.tabs.length" class="group/tabs flex min-w-0 items-center gap-2" :class="isNext ? 'ccm-next-tabs glass' : ''" :data-next-tabs="isNext || undefined">
  <button
    v-if="!focusOn && !isNext"
    type="button"
    class="ccm-btn-plain hidden shrink-0 md:inline-flex"
    :aria-pressed="sidebarOpen"
    :title="t('workspace.side.toggle')"
    :aria-label="t('workspace.side.toggle')"
    @click="toggleSidebar"
  >
    <PanelLeft :size="15" aria-hidden="true" />
  </button>
  <div
    ref="tabRow"
    class="ccm-tab-rail flex min-w-0 flex-1 items-center gap-1 rounded-inner outline-2 -outline-offset-2 transition-[background-color,outline-color] duration-(--ccm-dur-fast)"
    :class="dropToStrip ? 'bg-accent-soft outline-accent' : 'outline-transparent'"
    data-tab-row
    @dblclick="onStripDblClick"
  >
  <div
    v-show="!stageOn"
    ref="tabStrip"
    class="ccm-tabstrip relative flex min-w-0 items-center overflow-x-auto"
    role="tablist"
    :aria-label="t('workspace.tabs')"
    :data-fade-start="stripFade.start || undefined"
    :data-fade-end="stripFade.end || undefined"
    @wheel="onStripWheel"
    @scroll.passive="measureFade"
  >
    <span
      v-if="tabPill"
      aria-hidden="true"
      class="ccm-tab-on ccm-next-pill pointer-events-none absolute top-0 left-0 h-7 rounded-inner"
      :class="[tabAgentClass(workspace.activeTab), pillReady ? 'transition-[transform,width] duration-(--ccm-dur-slow) ease-out-quint' : '']"
      :style="{ width: `${tabPill.w}px`, transform: `translateX(${tabPill.x}px)` }"
    />
    <span
      v-if="dropCaret !== null"
      aria-hidden="true"
      class="pointer-events-none absolute top-1 bottom-1 left-0 z-10 w-0.5 rounded-full bg-accent motion-safe:transition-transform motion-safe:duration-(--ccm-dur-fast)"
      :style="{ transform: `translateX(${dropCaret - 1}px)` }"
      data-tab-caret
    />
    <TransitionGroup name="ccm-tab" tag="div" role="presentation" class="flex items-center gap-1" @before-leave="pinLeaving" @leave="onTabLeave">
    <div
      v-for="(tab, i) in shownTabs"
      :key="tab.key"
      role="presentation"
      :data-selected="tab === workspace.activeTab || undefined"
      :data-tab-item="tab.key"
      :data-tab-group-start="groupStartKeys.has(tab.key) || undefined"
      class="group relative inline-flex h-7 shrink-0 items-center rounded-inner text-xs transition-colors duration-(--ccm-dur-fast)"
      :class="[groupStartKeys.has(tab.key) ? 'ml-2 before:pointer-events-none before:absolute before:top-1.5 before:bottom-1.5 before:-left-[7px] before:w-px before:bg-line-strong' : '', tabAgentClass(tab), tab === workspace.activeTab ? 'text-ink' : 'text-ink-muted hover:bg-fill', dragSource?.kind === 'tab' && dragSource.key === tab.key ? 'text-ink-faint!' : '']"
      @contextmenu="onTabContext(tab, $event)"
    >
      <span
        class="ccm-tab-edge pointer-events-none absolute top-1.5 bottom-1.5 left-0.5 w-[3px] rounded-full"
        :data-tone="tabTone(tab)"
        aria-hidden="true"
        data-tab-project-edge
      />
      <span
        v-if="tabFlash[tab.key]"
        :key="tabFlash[tab.key]!.n"
        class="ccm-flash pointer-events-none absolute inset-0 rounded-inner"
        :class="FLASH_CLASS[tabFlash[tab.key]!.kind]"
        aria-hidden="true"
        :data-tab-flash="tabFlash[tab.key]!.kind"
      />
      <span
        v-if="isNext && dragSpring?.key === tab.key"
        :key="dragSpring.n"
        class="mist-spring"
        :style="{ '--mist-spring-ms': `${dragSpring.ms}ms` }"
        aria-hidden="true"
        data-drag-spring
      ><i /></span>
      <span
        v-if="groupStartKeys.size && (groupStartKeys.has(tab.key) || tab.key === shownTabKeys[0])"
        class="ml-2.5 max-w-[12ch] shrink-0 truncate text-2xs font-semibold text-ink-faint"
        :title="tabProjectName(tab)"
        data-strip-project
      >{{ tabProjectName(tab) }}</span>
      <div v-if="renaming === tab.key" class="flex h-full min-w-0 items-center pr-1 pl-1.5" :style="{ width: `${renameWidth}px` }" data-tab-renaming>
        <TabRenameInput :tab-key="tab.key" :initial="tab.name ?? tabName(tab)" @done="(saved) => onRenameDone(tab.key, saved)" />
      </div>
      <button
        v-else
        type="button"
        role="tab"
        :data-tab="tab.key"
        :aria-selected="tab === workspace.activeTab"
        :tabindex="tab === workspace.activeTab ? 0 : -1"
        class="inline-flex h-full max-w-[260px] min-w-0 cursor-pointer items-center gap-1.5 pr-1 pl-2.5"
        :title="tabTip(tab)"
        :aria-label="tabAria(tab)"
        @click="onTabClick(tab)"
        @dblclick.stop="startRename(tab)"
        @keydown="onTabKey($event, tab, i)"
      >
        <span v-if="isNext" class="ccm-next-mono relative" :data-tone="tabTone(tab)" aria-hidden="true" data-tab-mono>
          {{ tabMono(tab) }}
          <span v-if="tabSig(tab).signal" class="ccm-next-mono-dot" :class="statusMeta(tabSig(tab).signal!).text" :data-tab-signal="tabSig(tab).signal" :data-tab-status="tabSig(tab).signal" />
        </span>
        <span v-else class="grid size-[13px] shrink-0 place-items-center *:[grid-area:1/1]">
          <Transition name="ccm-fade">
            <span :key="tabSig(tab).signal ?? 'pane'" class="inline-flex" :data-tab-signal="tabSig(tab).signal ?? undefined" :data-tab-status="tabSig(tab).signal ?? undefined" aria-hidden="true">
              <StatusIcon v-if="tabSig(tab).signal" :status="tabSig(tab).signal!" :size="13" :animate="false" />
              <PaneIcon v-else-if="tabPrimary(tab)" :pane="tabPrimary(tab)!" :size="13" class="shrink-0" />
            </span>
          </Transition>
        </span>
        <span
          :key="labelFlash[tab.key] ?? 0"
          class="-mx-0.5 min-w-0 truncate rounded-[4px] px-0.5 font-medium"
          :class="labelFlash[tab.key] ? 'ccm-highlight' : ''"
          data-tab-label
        >{{ tabName(tab) }}</span>
        <span
          v-if="tabSig(tab).signal"
          class="shrink-0 text-2xs font-medium"
          :class="statusMeta(tabSig(tab).signal!).text"
          aria-hidden="true"
          data-tab-word
          >{{ t(tabSignalWordKey(tabSig(tab).signal!)) }}</span
        >
      </button>
      <button
        v-if="renaming !== tab.key"
        type="button"
        tabindex="-1"
        class="inline-flex size-5 shrink-0 cursor-pointer items-center justify-center rounded-[5px] text-ink-faint opacity-0 transition-opacity duration-(--ccm-dur-fast) hover:bg-fill-strong hover:text-ink focus-visible:opacity-100 group-hover:opacity-100 group-focus-within:opacity-100"
        :title="t('workspace.tabActions.label', { name: tabName(tab) })"
        :aria-label="t('workspace.tabActions.label', { name: tabName(tab) })"
        aria-haspopup="menu"
        data-tab-more
        @click.stop="openTabMenuFromKey(tab)"
      >
        <Ellipsis :size="12" aria-hidden="true" />
      </button>
      <button
        type="button"
        class="mr-1 inline-flex size-5 cursor-pointer items-center justify-center rounded-[5px] text-ink-faint transition-opacity duration-(--ccm-dur-fast) hover:bg-fill-strong hover:text-ink focus-visible:opacity-100 group-hover:opacity-100 group-focus-within:opacity-100"
        :class="tab === workspace.activeTab ? '' : 'opacity-0'"
        :title="t('workspace.closeTab')"
        :aria-label="`${t('workspace.closeTab')}: ${tabName(tab)}`"
        @click="closeTab(tab)"
      >
        <X :size="12" aria-hidden="true" />
      </button>
    </div>
    </TransitionGroup>
  </div>
  <button
    v-if="hiddenTabs.length && !stageOn"
    type="button"
    class="inline-flex h-7 shrink-0 cursor-pointer items-center gap-1 rounded-inner px-2 text-xs font-medium tabular-nums transition-colors duration-(--ccm-dur-fast) hover:bg-fill focus-visible:outline-2 focus-visible:outline-offset-[-2px] focus-visible:outline-accent"
    :class="hiddenNeeds ? 'text-st-waiting' : 'text-ink-muted hover:text-ink'"
    aria-haspopup="menu"
    :aria-label="t('tabsV93.moreAria', { n: hiddenTabs.length })"
    :title="t('tabsV93.moreTitle')"
    data-tab-overflow
    :data-tab-overflow-count="hiddenTabs.length"
    @click="openOverflow"
  >
    <BellRing v-if="hiddenNeeds" :size="11" aria-hidden="true" />
    {{ t('tabsV93.more', { n: hiddenTabs.length }) }}
  </button>
  <div ref="plusWrap" class="relative shrink-0" @keydown.esc.stop="closeMenu()" @focusout="onFocusOut">
    <button
      ref="menuTrigger"
      type="button"
      class="ccm-btn-plain"
      aria-haspopup="dialog"
      :aria-expanded="menuOpen"
      :aria-label="t('workspace.newLabel')"
      :title="t('workspace.newHint', { keys: isMac ? '⌘T' : 'Ctrl+Shift+T' })"
      data-tour="ws-new"
      @click="onPlusClick"
    >
      <Plus :size="16" aria-hidden="true" />
    </button>
    <Transition name="ccm-menu" @before-leave="retireOverlay">
      <div
        v-if="menuOpen"
        ref="menu"
        class="ccm-menu absolute top-full z-40 mt-1.5 w-[min(380px,calc(100vw-24px))] p-2"
        :class="menuAlignRight ? 'right-0 [--ccm-origin:top_right]' : 'left-0 [--ccm-origin:top_left]'"
        role="dialog"
        :aria-label="splitTarget ? t('groupsV99.pickTitle') : t('workspace.launch.title')"
        :data-split-project="splitTarget ? '' : undefined"
      >
        <p v-if="splitTarget" class="px-1 pb-2 text-xs font-semibold text-ink-muted">{{ t('groupsV99.pickTitle') }}</p>
        <LaunchPicker ref="menuPicker" :cwd="contextCwd" :pick-only="!!splitTarget" @resumed="closeMenu()" @resume="resumeInto" @launch="launch" @browser="openBrowserTab" @open-file="openFileTab" @changes="openChangesTab" @log="openLogTab" />
        <div v-if="!splitTarget && activeProject && (hasScripts || hasLayouts)" class="mt-1.5 flex flex-col border-t border-line pt-1.5">
          <button v-if="hasScripts" type="button" :class="MENU_ROW" data-menu="scripts" @click="openScriptsForActive()">
            <Play :size="14" class="shrink-0 text-ink-muted group-focus-visible/row:text-on-accent" aria-hidden="true" />{{ t('workspace.scripts.open') }}
          </button>
          <button v-if="hasLayouts" type="button" :class="MENU_ROW" data-menu="save-layout" :title="activeProject" @click="showLayouts(activeProject, folderName(activeProject), 'save')">
            <LayoutTemplate :size="14" class="shrink-0 text-ink-muted group-focus-visible/row:text-on-accent" aria-hidden="true" />{{ t('workspace.layouts.save') }}
          </button>
        </div>
      </div>
    </Transition>
  </div>
  </div>
  <div v-if="isNext && workspace.activeTab && !stageOn" class="shrink-0 opacity-0 transition-opacity duration-(--ccm-dur-fast) group-focus-within/tabs:opacity-100 group-hover/tabs:opacity-100 has-[[aria-expanded=true]]:opacity-100" data-layout-wrap>
    <LayoutMenu :disabled="presetDisabled" :current="currentPreset" @preset="nextLayout.applyPreset" @even="nextLayout.evenOut" />
  </div>
  <div ref="paneBar" class="flex min-w-0 shrink-0 items-center empty:hidden" data-pane-bar />
  <InboxChip />
  <StageSeg :shown="stageShown.length" :single="stageSingle" @said="announce" />
  <span v-if="!focusOn" class="mx-0.5 hidden h-4 w-px shrink-0 bg-line md:block" aria-hidden="true" data-explorer-divider />
  <button
    v-if="!focusOn"
    type="button"
    :class="isNext ? 'ccm-btn hidden shrink-0 md:inline-flex' : 'ccm-btn-plain hidden shrink-0 md:inline-flex'"
    :aria-pressed="explorerOn"
    :title="isNext ? t('mist.shell.explorerTip', { keys: shortcutText('wsExplorer', isMac) }) : t('workspace.explorer.toggle', { keys: shortcutText('wsExplorer', isMac) })"
    :aria-label="isNext ? t('mist.shell.explorerTip', { keys: shortcutText('wsExplorer', isMac) }) : t('workspace.explorer.toggle', { keys: shortcutText('wsExplorer', isMac) })"
    :data-active="isNext && explorerOn ? '' : undefined"
    data-explorer-toggle
    @click="onExplorerToggle"
  >
    <FolderTree v-if="isNext" :size="14" aria-hidden="true" />
    <span v-if="isNext" class="text-xs font-medium">{{ t('mist.shell.explorer') }}</span>
    <PanelRight v-else :size="15" aria-hidden="true" />
  </button>
</div>
</template>
