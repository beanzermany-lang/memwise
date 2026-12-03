// Single entry point to the backend. Inside Tauri it calls Rust; in a plain
// browser it serves the sample data from demo.ts so the UI can be previewed.

import type { AppView, Snapshot } from "./types";
import { demoQuit, demoSnapshot } from "./demo";

export const isTauri = typeof window !== "undefined" && "__TAURI_INTERNALS__" in window;

async function invoke<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  const { invoke } = await import("@tauri-apps/api/core");
  return invoke<T>(cmd, args);
}

export interface Api {
  demo: boolean;
  snapshot(): Promise<Snapshot>;
  quit(app: AppView): Promise<string>;
  reveal(path: string): Promise<void>;
}

const tauriApi: Api = {
  demo: false,
  snapshot: () => invoke("snapshot"),
  quit: (app) => invoke("quit_app", { key: app.key, pid: app.mainPid, start: app.mainStart }),
  async reveal(path) {
    const { revealItemInDir } = await import("@tauri-apps/plugin-opener");
    await revealItemInDir(path);
  },
};

const demoApi: Api = {
  demo: true,
  snapshot: async () => demoSnapshot(),
  quit: async (app) => demoQuit(app.key),
  reveal: async () => {},
};

export const api: Api = isTauri ? tauriApi : demoApi;
