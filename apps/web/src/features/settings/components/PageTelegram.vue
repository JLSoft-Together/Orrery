<script setup lang="ts">
import { hasTelegram, TelegramSettings } from '@features/telegram'
import { useUiStore } from '../../../core/stores/ui'
import SettingEmbed from './SettingEmbed.vue'

const ui = useUiStore()
</script>

<template>
  <div>
    <SettingEmbed v-if="hasTelegram" id="telegram"><TelegramSettings :open="ui.settingsOpen" /></SettingEmbed>
  </div>
</template>
