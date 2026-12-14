<script setup lang="ts">
import { ark } from "@ark-ui/vue/factory";
import { Switch } from "@ark-ui/vue/switch";
import { Globe, Pencil, WifiOff } from "@lucide/vue";
import { ICON_SIZE, ICON_STROKE } from "../constants";
import type { ProxyProfile, ProxyStatus } from "../types/proxy";

defineProps<{
  profiles: ProxyProfile[];
  status: ProxyStatus;
}>();

const emit = defineEmits<{
  edit: [id: number];
  /** `null` desactiva el proxy. */
  activate: [id: number | null];
}>();
</script>

<template>
  <ul class="list">
    <li class="row" :class="{ 'row--active': !status.enabled }">
      <span class="avatar avatar--direct"
        ><WifiOff :size="ICON_SIZE" :stroke-width="ICON_STROKE"
      /></span>
      <span class="row-body">
        <span class="row-name">Sin proxy</span>
        <span class="row-meta">Conexión directa</span>
      </span>
      <Switch.Root
        class="switch"
        :checked="!status.enabled"
        :disabled="!status.enabled"
        @update:checked="emit('activate', null)"
      >
        <Switch.Control class="switch-control"><Switch.Thumb class="switch-thumb" /></Switch.Control>
        <Switch.Label class="visually-hidden">Conexión directa</Switch.Label>
        <Switch.HiddenInput />
      </Switch.Root>
    </li>

    <li
      v-for="profile in profiles"
      :key="profile.id"
      class="row"
      :class="{ 'row--active': profile.id === status.activeId }"
    >
      <span class="avatar"><Globe :size="ICON_SIZE" :stroke-width="ICON_STROKE" /></span>
      <span class="row-body">
        <span class="row-name">{{ profile.name }}</span>
        <span class="row-meta">{{ profile.host }}:{{ profile.port }}</span>
      </span>
      <ark.button
        type="button"
        class="proxy-btn proxy-btn--icon"
        :aria-label="`Editar ${profile.name}`"
        :title="`Editar ${profile.name}`"
        @click="emit('edit', profile.id)"
      >
        <Pencil :size="14" :stroke-width="ICON_STROKE" />
      </ark.button>
      <Switch.Root
        class="switch"
        :checked="profile.id === status.activeId"
        @update:checked="emit('activate', $event ? profile.id : null)"
      >
        <Switch.Control class="switch-control"><Switch.Thumb class="switch-thumb" /></Switch.Control>
        <Switch.Label class="visually-hidden">Usar {{ profile.name }}</Switch.Label>
        <Switch.HiddenInput />
      </Switch.Root>
    </li>
  </ul>
</template>

<style scoped>
.list {
  display: flex;
  flex-direction: column;
  gap: 8px;
  margin: 0;
  padding: 0;
  list-style: none;
}

.row {
  display: flex;
  gap: 10px;
  align-items: center;
  padding: 10px;
  border: 1px solid var(--glass-border);
  border-radius: 14px;
  background: var(--glass);
  box-shadow:
    0 2px 8px var(--glass-shadow),
    inset 0 1px 0 var(--glass-highlight);
  transition:
    background 0.15s ease,
    border-color 0.15s ease;
}

.row--active {
  border-color: color-mix(in srgb, #16a34a 55%, var(--glass-border));
  background:
    linear-gradient(100deg, color-mix(in srgb, #16a34a 16%, transparent), transparent 75%),
    var(--glass);
}

.avatar {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 34px;
  height: 34px;
  border: 1px solid rgba(255, 255, 255, 0.3);
  border-radius: 10px;
  background: linear-gradient(135deg, #0d9488, #2b6cb0);
  color: #fff;
  box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.3);
}

.avatar--direct {
  background: linear-gradient(135deg, #64748b, #475569);
}

.row--active .avatar:not(.avatar--direct) {
  background: linear-gradient(135deg, #16a34a, #0d9488);
}

.row-body {
  display: flex;
  flex: 1;
  flex-direction: column;
  min-width: 0;
}

.row-name {
  overflow: hidden;
  font-weight: 600;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row-meta {
  overflow: hidden;
  color: var(--text-muted);
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.72rem;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.switch {
  display: inline-flex;
  flex-shrink: 0;
  align-items: center;
  cursor: pointer;
}

.switch[data-disabled] {
  cursor: default;
}

.switch-control {
  display: flex;
  align-items: center;
  box-sizing: border-box;
  width: 34px;
  height: 20px;
  padding: 2px;
  border: 1px solid var(--glass-border);
  border-radius: 999px;
  background: var(--glass);
  transition: background 0.15s ease;
}

.switch-control[data-state="checked"] {
  border-color: transparent;
  background: #16a34a;
}

.switch-control[data-focus-visible] {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.switch-thumb {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  background: var(--text-muted);
  transition:
    transform 0.15s ease,
    background 0.15s ease;
}

.switch-thumb[data-state="checked"] {
  background: #fff;
  transform: translateX(14px);
}
</style>
