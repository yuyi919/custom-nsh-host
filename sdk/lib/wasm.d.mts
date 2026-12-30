/** Trusted core Wasm modules with no imports. Numeric ABI: i32, f32, f64 and void. */
export interface WasmHandle {
  call(name: string, ...args: number[]): number | undefined;
  /** Returns a copy from the export named memory. */
  read(offset: number, length: number): Uint8Array;
  write(offset: number, bytes: Uint8Array): void;
  dispose(): void;
}
/** Pass nativeModule from nsh for Native and Web. Newer Native hosts compile
 * on a worker. Calls and memory access on the returned handle are synchronous. */
export declare function instantiateWasm(
  bytes: Uint8Array,
  nativeModule?: (specifier: string) => unknown,
): Promise<WasmHandle>;
