import { computed, onMounted, onUnmounted, ref } from "vue";
import type { UnlistenFn } from "@tauri-apps/api/event";
import {
  createProxy,
  deleteProxy,
  getProxyStatus,
  listProxies,
  onProxyChanged,
  saveProxy,
  setActiveProxy,
} from "../api/proxyBridge";
import type { ProxyDraft, ProxyProfile, ProxyStatus } from "../types/proxy";

export type ErrorReporter = (title: string, error: unknown) => void;

const DIRECT_STATUS: ProxyStatus = { enabled: false, server: null, activeId: null };

/**
 * Estado del panel de proxies
 *
 * Sincroniza perfiles y proxy activo con el backend, incluidos los cambios
 * hechos desde la bandeja. Crear, guardar o eliminar cierra el editor y deja
 * la lista a la vista.
 *
 * [Entrada]: Función para mostrar errores al usuario.
 * [Salida]: Estado reactivo y acciones sobre los perfiles.
 */
export function useProxies(reportError: ErrorReporter) {
  const profiles = ref<ProxyProfile[]>([]);
  const status = ref<ProxyStatus>(DIRECT_STATUS);
  /** Perfil abierto en el editor; `null` si se ve la lista o se está creando uno. */
  const selectedId = ref<number | null>(null);
  const creating = ref(false);

  const selected = computed(() => profiles.value.find((p) => p.id === selectedId.value) ?? null);
  const editing = computed(() => creating.value || selected.value !== null);

  async function refresh(): Promise<void> {
    const [list, current] = await Promise.all([listProxies(), getProxyStatus()]);
    profiles.value = list;
    status.value = current;
    if (!list.some((p) => p.id === selectedId.value)) {
      selectedId.value = null;
    }
  }

  async function attempt(title: string, action: () => Promise<void>): Promise<boolean> {
    try {
      await action();
      return true;
    } catch (e) {
      reportError(title, e);
      return false;
    }
  }

  function edit(id: number): void {
    creating.value = false;
    selectedId.value = id;
  }

  function startCreating(): void {
    creating.value = true;
    selectedId.value = null;
  }

  function close(): void {
    creating.value = false;
    selectedId.value = null;
  }

  function create(draft: ProxyDraft): Promise<boolean> {
    return attempt("No se pudo crear el proxy", async () => {
      await createProxy(draft);
      close();
      await refresh();
    });
  }

  function save(id: number, draft: ProxyDraft): Promise<boolean> {
    return attempt("No se pudo guardar el proxy", async () => {
      await saveProxy(id, draft);
      close();
      await refresh();
    });
  }

  function remove(id: number): Promise<boolean> {
    return attempt("No se pudo eliminar el proxy", async () => {
      await deleteProxy(id);
      close();
      await refresh();
    });
  }

  /** `null` vuelve a la conexión directa. */
  function activate(id: number | null): Promise<boolean> {
    return attempt("No se pudo cambiar el proxy", async () => {
      status.value = await setActiveProxy(id);
    });
  }

  let unlisten: Promise<UnlistenFn> | null = null;

  onMounted(() => {
    unlisten = onProxyChanged(() => {
      void attempt("No se pudo actualizar el estado del proxy", refresh);
    });
    void attempt("No se pudieron cargar los proxies", refresh);
  });

  onUnmounted(() => {
    void unlisten?.then((stop) => stop());
  });

  return {
    profiles,
    status,
    selected,
    creating,
    editing,
    edit,
    startCreating,
    close,
    create,
    save,
    remove,
    activate,
  };
}
