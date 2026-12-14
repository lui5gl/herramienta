<script setup lang="ts">
import { ColorPicker, parseColor, type Color } from "@ark-ui/vue/color-picker";
import { Slider } from "@ark-ui/vue/slider";
import { ToggleGroup } from "@ark-ui/vue/toggle-group";
import { Pipette } from "@lucide/vue";
import { computed, onBeforeUnmount, ref, watch } from "vue";
import { loadRecentColors, saveRecentColors } from "../api/penPrefs";
import { widthFor } from "../canvas/strokeRenderer";
import { usePenSession } from "../composables/usePenSession";
import {
  HIGHLIGHTER_ALPHA,
  ICON_STROKE,
  PEN_COLOR_LABELS,
  PEN_COLORS,
  PEN_WIDTH_MAX,
  PEN_WIDTH_MIN,
  PEN_WIDTHS,
  RECENT_COLORS_MAX,
} from "../constants";
import { PenTool } from "../types/pen";

const { tool, color, width } = usePenSession();
const colorLocked = computed(() => tool.value === PenTool.Eraser);

/*
|-------------------------------------------------------------------------------
| Color
|-------------------------------------------------------------------------------
*/

const presets: readonly string[] = PEN_COLORS;
const recent = ref<string[]>(loadRecentColors());

// El selector trabaja en HSB: reconvertir desde hex en cada cambio perdería el tono en grises y negros.
const pickerValue = ref<Color>(parseColor(color.value));
watch(color, (hex) => {
  if (pickerValue.value.toString("hex").toLowerCase() !== hex)
    pickerValue.value = parseColor(hex);
});

function onPickerChange(value: Color): void {
  pickerValue.value = value;
  color.value = value.toString("hex").toLowerCase();
}

const presetModel = computed<string[]>({
  get: () => (presets.includes(color.value) ? [color.value] : []),
  set: ([next]) => {
    if (next) color.value = next;
  },
});

// Se recuerda al cerrar el panel: guardar en cada arrastre llenaría la lista de tonos intermedios.
function rememberCustomColor(): void {
  const hex = color.value;
  if (presets.includes(hex)) return;
  recent.value = [hex, ...recent.value.filter((c) => c !== hex)].slice(
    0,
    RECENT_COLORS_MAX,
  );
  saveRecentColors(recent.value);
}

onBeforeUnmount(rememberCustomColor);

/*
|-------------------------------------------------------------------------------
| Grosor y vista previa
|-------------------------------------------------------------------------------
*/

const PREVIEW_MAX_STROKE = 34;

const widthModel = computed<number[]>({
  get: () => [width.value],
  set: ([next]) => {
    if (next !== undefined) width.value = next;
  },
});

const preview = computed(() => ({
  stroke:
    tool.value === PenTool.Eraser ? "rgba(255, 255, 255, 0.7)" : color.value,
  strokeWidth: Math.min(widthFor(tool.value, width.value), PREVIEW_MAX_STROKE),
  opacity: tool.value === PenTool.Highlighter ? HIGHLIGHTER_ALPHA + 0.25 : 1,
  dash: tool.value === PenTool.Eraser ? "2 6" : undefined,
}));
</script>

<template>
  <div class="panel">
    <!-- Color: deshabilitado con el borrador, que no tiene tinta -->
    <section
      class="section"
      :class="{ 'section--locked': colorLocked }"
      :inert="colorLocked"
    >
      <header class="section-head">
        <span class="section-title">Color</span>
        <span class="section-value">{{ color.toUpperCase() }}</span>
      </header>

      <ToggleGroup.Root
        v-model="presetModel"
        class="swatches"
        aria-label="Paleta"
        :deselectable="false"
      >
        <ToggleGroup.Item
          v-for="(swatch, i) in PEN_COLORS"
          :key="swatch"
          :value="swatch"
          class="swatch"
          :style="{ '--swatch': swatch }"
          :aria-label="PEN_COLOR_LABELS[swatch]"
          :title="`${PEN_COLOR_LABELS[swatch]} · ${i + 1}`"
        >
          <span class="swatch-key">{{ i + 1 }}</span>
        </ToggleGroup.Item>
      </ToggleGroup.Root>

      <div v-if="recent.length" class="recent">
        <span class="recent-label">Recientes</span>
        <button
          v-for="hex in recent"
          :key="hex"
          type="button"
          class="swatch swatch--small"
          :style="{ '--swatch': hex }"
          :aria-label="`Color ${hex}`"
          :aria-pressed="color === hex"
          :title="hex.toUpperCase()"
          @click="color = hex"
        />
      </div>

      <ColorPicker.Root
        :model-value="pickerValue"
        class="picker"
        inline
        format="hsba"
        @update:model-value="onPickerChange"
      >
        <ColorPicker.Area class="picker-area">
          <ColorPicker.AreaBackground class="picker-area-bg" />
          <ColorPicker.AreaThumb class="picker-thumb" />
        </ColorPicker.Area>
        <div class="picker-row">
          <ColorPicker.EyeDropperTrigger
            class="picker-eyedropper"
            aria-label="Tomar color de la pantalla"
            title="Cuentagotas"
          >
            <Pipette :size="16" :stroke-width="ICON_STROKE" />
          </ColorPicker.EyeDropperTrigger>
          <ColorPicker.ChannelSlider channel="hue" class="picker-hue">
            <ColorPicker.ChannelSliderTrack class="picker-hue-track" />
            <ColorPicker.ChannelSliderThumb class="picker-thumb" />
          </ColorPicker.ChannelSlider>
          <ColorPicker.ChannelInput
            channel="hex"
            class="picker-hex"
            spellcheck="false"
          />
        </div>
      </ColorPicker.Root>
    </section>

    <div class="divider" />

    <section class="section">
      <header class="section-head">
        <span class="section-title">Grosor</span>
        <span class="section-value">{{ width }} px</span>
      </header>

      <svg class="preview" viewBox="0 0 240 56" aria-hidden="true">
        <path
          d="M 18 36 C 58 6, 88 6, 120 28 S 182 50, 222 20"
          fill="none"
          stroke-linecap="round"
          :stroke="preview.stroke"
          :stroke-width="preview.strokeWidth"
          :stroke-opacity="preview.opacity"
          :stroke-dasharray="preview.dash"
        />
      </svg>

      <Slider.Root
        v-model="widthModel"
        class="slider"
        :min="PEN_WIDTH_MIN"
        :max="PEN_WIDTH_MAX"
        :step="1"
        :aria-label="['Grosor']"
      >
        <Slider.Control class="slider-control">
          <Slider.Track class="slider-track">
            <Slider.Range class="slider-range" />
          </Slider.Track>
          <Slider.Thumb :index="0" class="slider-thumb">
            <Slider.HiddenInput />
          </Slider.Thumb>
        </Slider.Control>
        <Slider.MarkerGroup class="slider-markers">
          <Slider.Marker
            v-for="(w, i) in PEN_WIDTHS"
            :key="w"
            :value="w"
            class="slider-marker"
          >
            <button
              type="button"
              class="marker-btn"
              :title="`${w}px · Shift+${i + 1}`"
              @click="width = w"
            >
              {{ w }}
            </button>
          </Slider.Marker>
        </Slider.MarkerGroup>
      </Slider.Root>
    </section>
  </div>
</template>

<style scoped>
.panel {
  display: flex;
  flex-direction: column;
  gap: 12px;
  width: 268px;
}

.section {
  display: flex;
  flex-direction: column;
  gap: 10px;
  transition: opacity 0.15s ease;
}

.section--locked {
  opacity: 0.35;
}

.section-head {
  display: flex;
  align-items: baseline;
  justify-content: space-between;
}

.section-title {
  color: var(--accent);
  font-size: 11px;
  font-weight: 600;
  letter-spacing: 0.06em;
  text-transform: uppercase;
}

.section-value {
  color: var(--text-muted);
  font-family: "Geist Mono Variable", monospace;
  font-size: 11px;
}

.divider {
  height: 1px;
  background: var(--hairline);
}

/* ---------- Muestras ---------- */

.swatches {
  display: grid;
  grid-template-columns: repeat(8, 1fr);
  gap: 6px;
}

.swatch {
  position: relative;
  aspect-ratio: 1;
  padding: 0;
  border: none;
  border-radius: 9px;
  background: var(--swatch);
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.22);
  cursor: pointer;
  transition:
    transform 0.12s ease,
    box-shadow 0.12s ease;
}

.swatch:hover {
  transform: translateY(-1px) scale(1.06);
}

.swatch[data-state="on"],
.swatch[aria-pressed="true"] {
  box-shadow:
    inset 0 0 0 1px rgba(255, 255, 255, 0.2),
    0 0 0 2px rgba(18, 18, 24, 0.9),
    0 0 0 4px #fff,
    0 0 16px color-mix(in srgb, var(--swatch) 70%, transparent);
}

.swatch:focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 3px;
}

/* Contraste automático del dígito sobre cualquier muestra */
.swatch-key {
  position: absolute;
  right: 3px;
  bottom: 1px;
  color: var(--swatch);
  filter: invert(1) grayscale(1) contrast(9);
  font-family: "Geist Mono Variable", monospace;
  font-size: 9px;
  opacity: 0;
  transition: opacity 0.12s ease;
}

.swatches:hover .swatch-key {
  opacity: 0.75;
}

.recent {
  display: flex;
  align-items: center;
  gap: 6px;
}

.recent-label {
  margin-right: auto;
  color: var(--text-muted);
  font-size: 11px;
}

.swatch--small {
  width: 20px;
  border-radius: 50%;
}

/* ---------- Selector de color (Ark UI) ---------- */

.picker {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.picker-area {
  position: relative;
  height: 112px;
  overflow: hidden;
  border-radius: 10px;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.15);
  touch-action: none;
}

.picker-area-bg {
  width: 100%;
  height: 100%;
}

.picker-thumb {
  width: 14px;
  height: 14px;
  border-radius: 50%;
  outline: none;
  box-shadow:
    0 0 0 2px #fff,
    0 0 0 3px rgba(0, 0, 0, 0.35),
    0 2px 6px rgba(0, 0, 0, 0.4);
  transform: translate(-50%, -50%);
}

.picker-thumb:focus-visible {
  box-shadow:
    0 0 0 2px #fff,
    0 0 0 4px var(--accent);
}

.picker-row {
  display: flex;
  align-items: center;
  gap: 8px;
}

.picker-eyedropper {
  display: grid;
  flex-shrink: 0;
  place-items: center;
  width: 30px;
  height: 30px;
  padding: 0;
  border: 1px solid var(--hairline);
  border-radius: 9px;
  background: rgba(255, 255, 255, 0.06);
  color: inherit;
  cursor: pointer;
}

.picker-eyedropper:hover {
  background: rgba(255, 255, 255, 0.14);
}

.picker-hue {
  position: relative;
  flex: 1;
  height: 12px;
}

.picker-hue-track {
  height: 12px;
  border-radius: 999px;
  box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.15);
}

.picker-hex {
  box-sizing: border-box;
  width: 76px;
  height: 30px;
  padding: 0 8px;
  border: 1px solid var(--hairline);
  border-radius: 9px;
  background: rgba(0, 0, 0, 0.25);
  color: inherit;
  font-family: "Geist Mono Variable", monospace;
  font-size: 12px;
  text-transform: uppercase;
  outline: none;
  user-select: text;
}

.picker-hex:focus {
  border-color: var(--accent);
}

/* ---------- Grosor ---------- */

.preview {
  height: 56px;
  border-radius: 10px;
  background:
    radial-gradient(
        circle at 1px 1px,
        rgba(255, 255, 255, 0.08) 1px,
        transparent 0
      )
      0 0 / 12px 12px,
    rgba(0, 0, 0, 0.2);
  box-shadow: inset 0 0 0 1px var(--hairline);
}

.preview path {
  transition:
    stroke-width 0.12s ease,
    stroke 0.12s ease;
}

.slider {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.slider-control {
  position: relative;
  display: flex;
  align-items: center;
  height: 20px;
}

.slider-track {
  flex: 1;
  height: 6px;
  overflow: hidden;
  border-radius: 999px;
  background: rgba(255, 255, 255, 0.12);
}

.slider-range {
  height: 100%;
  background: var(--accent-gradient);
}

.slider-thumb {
  width: 16px;
  height: 16px;
  border-radius: 50%;
  outline: none;
  background: #fff;
  box-shadow:
    0 0 0 3px rgba(255, 95, 109, 0.35),
    0 2px 6px rgba(0, 0, 0, 0.4);
  transition: box-shadow 0.12s ease;
}

.slider-thumb:focus-visible,
.slider-thumb[data-dragging] {
  box-shadow:
    0 0 0 5px rgba(255, 95, 109, 0.45),
    0 2px 6px rgba(0, 0, 0, 0.4);
}

.slider-markers {
  position: relative;
  height: 18px;
}

.marker-btn {
  padding: 1px 5px;
  border: none;
  border-radius: 5px;
  background: transparent;
  color: var(--text-muted);
  font-family: "Geist Mono Variable", monospace;
  font-size: 10px;
  cursor: pointer;
  translate: -50% 0;
}

.marker-btn:hover {
  background: rgba(255, 255, 255, 0.12);
  color: var(--text);
}

.slider-marker[data-state="at-value"] .marker-btn {
  color: var(--text);
  font-weight: 600;
}
</style>
