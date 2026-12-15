<script setup lang="ts">
import { Clipboard } from "@ark-ui/vue/clipboard";
import { Dialog } from "@ark-ui/vue/dialog";
import { Check, Copy } from "@lucide/vue";
import { ref, watch } from "vue";

const props = defineProps<{
  /** Qué se comparte, en minúscula y con artículo («el script», «la macro»). */
  subject: string;
  /** Genera el código de la versión guardada. */
  load: () => Promise<string>;
}>();

/** El diálogo no trae disparador: lo abre quien lo usa (p. ej. un menú). */
const open = defineModel<boolean>("open", { default: false });

const ICON_SIZE = 14;
const ICON_STROKE = 2;

const code = ref("");
const error = ref<string | null>(null);

watch(open, async (isOpen) => {
  if (!isOpen) {
    return;
  }
  code.value = "";
  error.value = null;
  try {
    code.value = await props.load();
  } catch (e) {
    error.value = String(e);
  }
});
</script>

<template>
  <Dialog.Root v-model:open="open" lazy-mount unmount-on-exit>
    <Teleport to="body">
      <Dialog.Backdrop class="dialog-backdrop" />
      <Dialog.Positioner class="dialog-positioner">
        <Dialog.Content class="dialog share">
          <Dialog.Title class="dialog-title">Compartir {{ subject }}</Dialog.Title>
          <Dialog.Description class="dialog-desc">
            Envía este código a otra persona; lo pega en <strong>Importar</strong>.
            Si después actualizas {{ subject }}, comparte el código nuevo: se
            reconocerá como una versión más reciente.
          </Dialog.Description>
          <p v-if="error" class="error" role="alert">{{ error }}</p>
          <Clipboard.Root v-else :model-value="code" class="clipboard">
            <Clipboard.Label class="visually-hidden">Código para compartir</Clipboard.Label>
            <Clipboard.Control class="control">
              <Clipboard.Input class="code" placeholder="Generando…" readonly />
              <Clipboard.Trigger
                class="primary-button"
                aria-label="Copiar código"
                :disabled="code === ''"
              >
                <Clipboard.Indicator>
                  <Copy :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                  <template #copied>
                    <Check :size="ICON_SIZE" :stroke-width="ICON_STROKE" />
                  </template>
                </Clipboard.Indicator>
                Copiar
              </Clipboard.Trigger>
            </Clipboard.Control>
          </Clipboard.Root>
          <div class="dialog-actions">
            <Dialog.CloseTrigger type="button" class="ghost-button">Cerrar</Dialog.CloseTrigger>
          </div>
        </Dialog.Content>
      </Dialog.Positioner>
    </Teleport>
  </Dialog.Root>
</template>

<style scoped>
.share {
  width: min(520px, calc(100vw - 48px));
}

.control {
  display: flex;
  gap: 8px;
  margin-bottom: 16px;
}

.code {
  flex: 1;
  min-width: 0;
  padding: 7px 10px;
  border: 1px solid var(--border);
  border-radius: 8px;
  background: var(--field);
  color: inherit;
  font-family: "Geist Mono Variable", monospace;
  font-size: 0.8rem;
}

.error {
  margin: 0 0 16px;
  color: var(--danger);
  font-size: 0.85rem;
}
</style>
