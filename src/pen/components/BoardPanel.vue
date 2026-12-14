<script setup lang="ts">
import { useFormatHotkey } from "@ark-ui/vue/hotkeys";
import { ToggleGroup } from "@ark-ui/vue/toggle-group";
import { computed } from "vue";
import { usePenSession } from "../composables/usePenSession";
import { BOARD_COLORS } from "../constants";
import { Board, type BoardOption } from "../types/pen";

defineProps<{ options: readonly BoardOption[] }>();

const { board, setBoard } = usePenSession();
const formatHotkey = useFormatHotkey();

const model = computed<string[]>({
  get: () => [board.value],
  set: ([next]) => {
    const match = Object.values(Board).find((b) => b === next);
    if (match) setBoard(match);
  },
});
</script>

<template>
  <div class="panel">
    <span class="title">Fondo</span>
    <ToggleGroup.Root
      v-model="model"
      class="cards"
      aria-label="Fondo"
      :deselectable="false"
    >
      <ToggleGroup.Item
        v-for="opt in options"
        :key="opt.board"
        :value="opt.board"
        class="card"
        :aria-label="opt.label"
      >
        <span
          class="thumb"
          :class="{ 'thumb--clear': opt.board === Board.None }"
          :style="
            opt.board === Board.None
              ? undefined
              : { background: BOARD_COLORS[opt.board] }
          "
        >
          <!-- Garabato de muestra con la tinta legible sobre cada fondo -->
          <svg viewBox="0 0 64 40" aria-hidden="true">
            <path
              d="M 10 28 C 20 8, 30 8, 34 20 S 48 34, 56 12"
              fill="none"
              stroke-width="3"
              stroke-linecap="round"
              :stroke="opt.board === Board.White ? '#1c1c1f' : '#ff5f6d'"
            />
          </svg>
        </span>
        <span class="card-label">{{ opt.label }}</span>
        <kbd v-if="opt.hotkey">{{ formatHotkey(opt.hotkey) }}</kbd>
      </ToggleGroup.Item>
    </ToggleGroup.Root>
  </div>
</template>

<style scoped>
.panel {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.title {
  color: var(--accent);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}

.cards {
  display: grid;
  grid-template-columns: repeat(3, 104px);
  gap: 8px;
}

.card {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding: 6px 6px 8px;
  border: 1px solid var(--hairline);
  border-radius: 12px;
  background: rgba(255, 255, 255, 0.04);
  color: inherit;
  font: inherit;
  font-size: 12px;
  cursor: pointer;
  transition:
    background-color 0.12s ease,
    border-color 0.12s ease,
    transform 0.12s ease;
}

.card:hover {
  background: rgba(255, 255, 255, 0.1);
  transform: translateY(-1px);
}

.card[data-state="on"] {
  border-color: transparent;
  background: rgba(255, 255, 255, 0.12);
  box-shadow:
    0 0 0 2px #ff5f6d,
    0 8px 20px rgba(255, 95, 109, 0.25);
}

.card:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.thumb {
  display: grid;
  place-items: center;
  width: 100%;
  aspect-ratio: 16 / 10;
  border-radius: 8px;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.2);
}

.thumb svg {
  width: 70%;
}

/* Damero: representa el escritorio visible a través de la superposición */
.thumb--clear {
  background: repeating-conic-gradient(
      rgba(255, 255, 255, 0.14) 0 25%,
      rgba(255, 255, 255, 0.04) 0 50%
    )
    0 0 / 12px 12px;
}

.card-label {
  white-space: nowrap;
}

.card kbd {
  font-size: 10px;
}
</style>
