// Espejo de src-tauri/src/proxy/model.rs
export interface ProxyProfile {
  id: number;
  name: string;
  host: string;
  port: number;
  bypass: string[];
}

/** Campos editables; la identidad la asigna el backend. */
export type ProxyDraft = Omit<ProxyProfile, "id">;

/** Estado leído de Windows, no del almacén de perfiles. */
export interface ProxyStatus {
  enabled: boolean;
  server: string | null;
  /** `null` si el proxy está desactivado o es ajeno a la app. */
  activeId: number | null;
}
