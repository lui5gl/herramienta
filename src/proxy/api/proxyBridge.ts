import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type { ProxyDraft, ProxyProfile, ProxyStatus } from "../types/proxy";

// Debe coincidir con src-tauri/src/proxy/mod.rs
const CHANGED_EVENT = "proxy:changed";

export function listProxies(): Promise<ProxyProfile[]> {
  return invoke<ProxyProfile[]>("list_proxies");
}

export function getProxyStatus(): Promise<ProxyStatus> {
  return invoke<ProxyStatus>("get_proxy_status");
}

export function createProxy(draft: ProxyDraft): Promise<ProxyProfile> {
  return invoke<ProxyProfile>("create_proxy", { draft });
}

/** Si el perfil es el activo, el backend vuelve a aplicarlo con los datos nuevos. */
export function saveProxy(id: number, draft: ProxyDraft): Promise<ProxyProfile> {
  return invoke<ProxyProfile>("save_proxy", { id, draft });
}

export function deleteProxy(id: number): Promise<void> {
  return invoke<void>("delete_proxy", { id });
}

/** `null` desactiva el proxy y vuelve a la conexión directa. */
export function setActiveProxy(id: number | null): Promise<ProxyStatus> {
  return invoke<ProxyStatus>("set_active_proxy", { id });
}

/** Cambios de perfiles o del proxy activo, también los hechos desde la bandeja. */
export function onProxyChanged(handler: () => void): Promise<UnlistenFn> {
  return listen(CHANGED_EVENT, handler);
}
