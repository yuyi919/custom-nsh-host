import * as Native from "baldron-nsh-native";

interface QuickSearch {
  appsReady(): boolean;
  apps(query: string): Promise<{ name: string; path: string }[]>;
  files(root: string, query: string): Promise<string[]>;
}

// Optional exports vary by platform and build. Avoid named imports that break older hosts.
const optional = Native as typeof Native & { QuickSearch?: QuickSearch; WasmInstance?: unknown };
export const quick = optional.QuickSearch;
export const hasWasm = typeof optional.WasmInstance === "function";
export const hasFff = typeof Native.Fff?.search === "function";
