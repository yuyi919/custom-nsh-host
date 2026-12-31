// The native types are generated from the selected platform's registry at setup.
import type { LocalCatalog } from "baldron-nsh-native";

export declare function requireCatalog(manifest: unknown): void;
/** Open a custom-host namespace. Zero selects the default 120 second idle lifetime. */
export declare function openCatalog(
  native: typeof LocalCatalog,
  namespace: string,
  idleSeconds?: number,
): Promise<LocalCatalog>;
/** Assemble a stable snapshot from bounded pages of metadata and local paths. */
export declare function readCatalog(catalog: LocalCatalog): ReturnType<LocalCatalog["list"]>;
