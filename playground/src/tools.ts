// Optional interface so a released Native host without FileTools can still load this page.
import * as Native from "baldron-nsh-native";

export interface FileEntry {
  name: string;
  path: string;
  kind: string;
  icon: string;
  bytes: number;
  modified: number;
  readonly: boolean;
}
export interface Place { name: string; path: string }
export interface FilePage {
  path: string;
  parent: string;
  entries: FileEntry[];
  total: number;
  skipped: number;
  truncated: boolean;
}
export interface GitReport {
  available: boolean;
  found: boolean;
  version: string;
  root: string;
  branch: string;
  head: string;
  ahead: number;
  behind: number;
  staged: number;
  unstaged: number;
  untracked: number;
  conflicts: number;
  truncated: boolean;
  changes: { code: string; path: string }[];
}
export interface DiskReport {
  directories: number;
  files: number;
  skipped: number;
  bytes: number;
  truncated: boolean;
  elapsedMs: number;
  otherFiles: number;
  otherBytes: number;
  types: { extension: string; files: number; bytes: number }[];
  largest: { path: string; bytes: number }[];
}
export interface FilePreview {
  kind: string;
  format: string;
  bytes: number;
  truncated: boolean;
  text: string;
  thumbnail: string;
  width: number;
  height: number;
}

interface Tools {
  list(path: string, offset: number): Promise<FilePage>;
  places(): Promise<Place[]>;
  gitStatus(path: string): Promise<GitReport>;
  analyze(path: string, limit: number): Promise<DiskReport>;
  preview(path: string): Promise<FilePreview>;
  createFolder(name: string): Promise<string>;
  copyFile(path: string, name: string): Promise<string>;
  archive(paths: string[], name: string): Promise<string>;
  verifyArchive(path: string): Promise<number>;
  sha256(path: string): Promise<string>;
  verifySha256(path: string, expected: string): Promise<boolean>;
}
export const tools: Tools | undefined = (Native as typeof Native & { FileTools?: Tools }).FileTools;

export function bytes(size: number) {
  if (size < 1024) return size + " B";
  if (size < 1048576) return (size / 1024).toFixed(1) + " KiB";
  if (size < 1073741824) return (size / 1048576).toFixed(1) + " MiB";
  return (size / 1073741824).toFixed(2) + " GiB";
}
