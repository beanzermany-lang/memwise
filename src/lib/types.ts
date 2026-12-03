export type Category =
  "browser" | "dev" | "chat" | "media" | "work" | "background" | "app" | "system";

export type QuitPolicy = "safe" | "careful" | "never";

export interface ProcSummary {
  pid: number;
  name: string;
  memory: number;
  /** Percent of one core. */
  cpu: number;
}

export interface AppView {
  key: string;
  name: string;
  path: string | null;
  binary: string;
  bundle: string | null;
  memory: number;
  /** Sum over the app's processes, in percent of one core. */
  cpu: number;
  mainPid: number;
  mainStart: number;
  ownUser: boolean;
  processCount: number;
  processes: ProcSummary[];
  displayName: string;
  category: Category;
  description: string | null;
  quit: QuitPolicy;
  tip: string | null;
  known: boolean;
  canQuit: boolean;
  quitBlocked: string | null;
}

export interface Machine {
  totalMemory: number;
  usedMemory: number;
  availableMemory: number;
  totalSwap: number;
  usedSwap: number;
  cpuCount: number;
  /** Whole machine, 0–100. */
  cpuUsage: number;
  processCount: number;
}

export interface Insight {
  level: "warn" | "info" | "ok";
  title: string;
  detail: string;
  appKey: string | null;
}

export interface Snapshot {
  machine: Machine;
  apps: AppView[];
  insights: Insight[];
  takenAt: number;
}

export type Metric = "memory" | "cpu";

export interface Rect {
  x: number;
  y: number;
  w: number;
  h: number;
}
