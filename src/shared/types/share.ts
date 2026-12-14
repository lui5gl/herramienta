// Espejo de src-tauri/src/share.rs

/** Qué pasará al importar respecto a la copia local con el mismo UUID. */
export enum ImportStatus {
  New = "new",
  Update = "update",
  Same = "same",
  Diverged = "diverged",
}

export interface LocalCopy {
  id: number;
  revision: number;
}

/** Datos comunes que muestra el diálogo de importación; cada módulo añade su detalle. */
export interface ImportPreviewView {
  name: string;
  /** Descripción breve del contenido (lenguaje, líneas, pasos…). */
  detail: string;
  revision: number;
  status: ImportStatus;
  local: LocalCopy | null;
}
