<script setup lang="ts">
import { computed } from "vue";
import { Dialog } from "@ark-ui/vue/dialog";
import { useFormatHotkey, useHotkeyRegistrations } from "@ark-ui/vue/hotkeys";
import { X } from "@lucide/vue";
import { HotkeyCategory } from "../types/pen";

const open = defineModel<boolean>("open", { required: true });

// Se genera del propio registro de atajos, así nunca se desincroniza.
const registrations = useHotkeyRegistrations();
const sections = computed(() =>
  Object.values(HotkeyCategory).map((category) => ({
    category,
    commands: registrations.value.filter((c) => c.category === category),
  })),
);
const formatHotkey = useFormatHotkey();
</script>

<template>
  <Dialog.Root v-model:open="open">
    <Teleport to="body">
      <Dialog.Backdrop class="help-backdrop" />
      <Dialog.Positioner class="help-positioner">
        <Dialog.Content class="help">
          <header class="help-header">
            <Dialog.Title class="help-title">Atajos de teclado</Dialog.Title>
            <Dialog.CloseTrigger class="help-close" aria-label="Cerrar">
              <X :size="16" :stroke-width="2" />
            </Dialog.CloseTrigger>
          </header>
          <Dialog.Description class="help-desc">
            Shift al dibujar una forma la ajusta a 45° o a proporción 1:1.
          </Dialog.Description>
          <div class="help-grid">
            <section v-for="section in sections" :key="section.category">
              <h3 class="help-section">{{ section.category }}</h3>
              <dl>
                <div v-for="cmd in section.commands" :key="cmd.id" class="help-row">
                  <dt>{{ cmd.label }}</dt>
                  <dd><kbd>{{ formatHotkey(cmd.hotkey) }}</kbd></dd>
                </div>
              </dl>
            </section>
          </div>
        </Dialog.Content>
      </Dialog.Positioner>
    </Teleport>
  </Dialog.Root>
</template>

<style scoped>
.help-backdrop {
  position: fixed;
  inset: 0;
  background: rgba(0, 0, 0, 0.35);
}

.help-positioner {
  position: fixed;
  inset: 0;
  display: grid;
  place-items: center;
}

.help {
  width: min(760px, calc(100vw - 48px));
  max-height: calc(100vh - 48px);
  overflow-y: auto;
  padding: 20px 22px;
  border: 1px solid rgba(255, 255, 255, 0.18);
  border-radius: 20px;
  background:
    linear-gradient(135deg, rgba(255, 255, 255, 0.1), rgba(255, 255, 255, 0.02)),
    rgba(18, 18, 24, 0.82);
  backdrop-filter: blur(28px) saturate(190%);
  color: rgba(255, 255, 255, 0.95);
  box-shadow:
    0 24px 64px rgba(0, 0, 0, 0.45),
    inset 0 1px 0 rgba(255, 255, 255, 0.22);
  outline: none;
}

.help-backdrop[data-state="open"],
.help[data-state="open"] {
  animation: help-in 0.15s ease-out;
}

.help-backdrop[data-state="closed"],
.help[data-state="closed"] {
  animation: help-out 0.1s ease-in;
}

@keyframes help-in {
  from {
    opacity: 0;
    transform: scale(0.96);
  }
}

@keyframes help-out {
  to {
    opacity: 0;
    transform: scale(0.96);
  }
}

.help-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.help-title {
  margin: 0;
  font-size: 16px;
  font-weight: 600;
}

.help-close {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  padding: 0;
  border: none;
  border-radius: 5px;
  background: transparent;
  color: inherit;
  cursor: pointer;
}

.help-close:hover {
  background: rgba(255, 255, 255, 0.18);
}

.help-desc {
  margin: 4px 0 16px;
  color: rgba(255, 255, 255, 0.6);
  font-size: 12px;
}

.help-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 18px 24px;
}

.help-section {
  margin: 0 0 6px;
  /* Teletransportado a body: fuera del alcance de las variables de .overlay */
  color: #4cc2ff;
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.05em;
  text-transform: uppercase;
}

.help dl {
  margin: 0;
}

.help-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 4px 0;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
  font-size: 12px;
}

.help-row dt {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.help-row dd {
  margin: 0;
  flex-shrink: 0;
}
</style>
