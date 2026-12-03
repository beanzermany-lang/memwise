// Sample data used when the UI runs in a plain browser (no Tauri backend).
// Powers the browser demo, README screenshots and UI tests. Values drift a
// little on every poll so the treemap looks alive.

import type { AppView, Category, Insight, QuitPolicy, Snapshot } from "./types";

const GiB = 1024 ** 3;
const MiB = 1024 ** 2;

interface Spec {
  name: string;
  binary: string;
  category: Category;
  mb: number;
  cpu: number;
  procs: number;
  quit: QuitPolicy;
  description: string;
  tip?: string;
  own?: boolean;
  blocked?: string;
  processName?: string;
}

const SPECS: Spec[] = [
  {
    name: "Google Chrome",
    binary: "google chrome",
    category: "browser",
    mb: 4600,
    cpu: 180,
    procs: 41,
    quit: "safe",
    processName: "Google Chrome Helper (Renderer)",
    description:
      "Web browser. Every tab and extension runs in its own process, so memory adds up quickly.",
    tip: "Close tabs you don't need, or turn on Memory Saver in Chrome's Performance settings.",
  },
  {
    name: "Docker",
    binary: "com.docker.backend",
    category: "dev",
    mb: 1900,
    cpu: 45,
    procs: 6,
    quit: "careful",
    description: "Runs containers in a virtual machine that reserves memory up front.",
    tip: "Stop containers you don't need, or lower the memory limit in Docker Desktop's Resources settings.",
  },
  {
    name: "Visual Studio Code",
    binary: "code",
    category: "dev",
    mb: 1300,
    cpu: 120,
    procs: 14,
    quit: "safe",
    processName: "Code Helper (Plugin)",
    description: "Code editor. Extensions and language servers each run in their own process.",
  },
  {
    name: "Slack",
    binary: "slack",
    category: "chat",
    mb: 820,
    cpu: 8,
    procs: 6,
    quit: "safe",
    processName: "Slack Helper (Renderer)",
    description: "Team chat. Each signed-in workspace adds memory.",
  },
  {
    name: "Microsoft Teams",
    binary: "msteams",
    category: "chat",
    mb: 760,
    cpu: 30,
    procs: 7,
    quit: "safe",
    description: "Chat and meetings. Its web content runs in WebView processes, counted here.",
  },
  {
    name: "WindowServer",
    binary: "windowserver",
    category: "system",
    mb: 640,
    cpu: 70,
    procs: 1,
    quit: "never",
    own: false,
    blocked: "It's part of the operating system.",
    description:
      "Draws everything you see on screen. More windows, displays and animations mean more memory.",
  },
  {
    name: "Spotify",
    binary: "spotify",
    category: "media",
    mb: 510,
    cpu: 12,
    procs: 5,
    quit: "safe",
    description: "Music streaming. It also caches songs and artwork.",
  },
  {
    name: "Node.js",
    binary: "node",
    category: "dev",
    mb: 480,
    cpu: 95,
    procs: 3,
    quit: "careful",
    description: "A JavaScript program: a dev server, a build tool or a script you started.",
  },
  {
    name: "Figma",
    binary: "figma",
    category: "work",
    mb: 450,
    cpu: 6,
    procs: 4,
    quit: "safe",
    description: "Documents, notes or design. Large or many open files take more memory.",
  },
  {
    name: "Web pages (Safari and apps)",
    binary: "com.apple.webkit.webcontent",
    category: "system",
    mb: 420,
    cpu: 10,
    procs: 6,
    quit: "never",
    blocked: "Quitting it would break something the system needs.",
    description: "Each open Safari tab, and web views inside other apps, run here.",
  },
  {
    name: "Spotlight indexing",
    binary: "mds_stores",
    category: "system",
    mb: 260,
    cpu: 60,
    procs: 3,
    quit: "never",
    own: false,
    blocked: "It runs as another user, usually the system, so memwise leaves it alone.",
    description:
      "Builds the search index for Spotlight. Busy after updates or when many files change, then it settles down.",
  },
  {
    name: "Dropbox",
    binary: "dropbox",
    category: "background",
    mb: 240,
    cpu: 4,
    procs: 2,
    quit: "careful",
    description: "Keeps your Dropbox folder in sync. Large folders take more memory to watch.",
  },
  {
    name: "macOS kernel",
    binary: "kernel_task",
    category: "system",
    mb: 1100,
    cpu: 35,
    procs: 1,
    quit: "never",
    own: false,
    blocked: "It's part of the operating system.",
    description:
      "The core of macOS. It also holds back the CPU when the Mac gets hot, which can look like high usage.",
  },
  {
    name: "Adobe Creative Cloud",
    binary: "creative cloud",
    category: "background",
    mb: 210,
    cpu: 5,
    procs: 5,
    quit: "safe",
    description:
      "Adobe's updater, sync and sign-in helpers. They run even when no Adobe app is open.",
  },
  {
    name: "Notes",
    binary: "notes",
    category: "app",
    mb: 150,
    cpu: 0.5,
    procs: 1,
    quit: "safe",
    description: "",
  },
  {
    name: "1Password",
    binary: "1password",
    category: "background",
    mb: 140,
    cpu: 0.3,
    procs: 2,
    quit: "safe",
    description: "Password manager. Quitting it locks it until you open it again.",
  },
];

const removed = new Set<string>();
let tick = 0;

function rng(seed: number) {
  return () => {
    seed = (seed * 1664525 + 1013904223) % 4294967296;
    return seed / 4294967296;
  };
}

function build(): Snapshot {
  tick++;
  const r = rng(17 + tick * 7919);
  let pid = 400;
  const apps: AppView[] = SPECS.filter((s) => !removed.has(s.binary)).map((s) => {
    const drift = 1 + (r() - 0.5) * 0.06;
    const total = s.mb * MiB * drift;
    const main = pid;
    const procs = Array.from({ length: s.procs }, (_, i) => {
      const weight = i === 0 ? 0.3 : (0.7 / Math.max(1, s.procs - 1)) * (0.4 + r() * 1.2);
      return {
        pid: pid++,
        name: i === 0 ? s.name : (s.processName ?? s.name),
        memory: Math.round(total * (s.procs === 1 ? 1 : weight)),
        cpu: (s.cpu * (0.5 + r())) / s.procs,
      };
    });
    procs.sort((a, b) => b.memory - a.memory);
    const memory = procs.reduce((t, p) => t + p.memory, 0);
    const own = s.own ?? true;
    const blocked = s.blocked ?? null;
    const canQuit = !blocked && s.quit !== "never";
    return {
      key: `demo:${s.binary}`,
      name: s.name,
      path: `/Applications/${s.name}.app`,
      binary: s.binary,
      bundle: s.name,
      memory,
      cpu: procs.reduce((t, p) => t + p.cpu, 0),
      mainPid: main,
      mainStart: 1_700_000_000,
      ownUser: own,
      processCount: s.procs,
      processes: procs,
      displayName: s.name,
      category: s.category,
      description: s.description || null,
      quit: s.quit,
      tip: s.tip ?? null,
      known: !!s.description,
      canQuit,
      quitBlocked: canQuit
        ? null
        : (blocked ?? "Quitting it would break something the system needs."),
    } satisfies AppView;
  });
  apps.sort((a, b) => b.memory - a.memory);

  const totalMemory = 16 * GiB;
  const appsMem = apps.reduce((t, a) => t + a.memory, 0);
  const usedMemory = Math.min(totalMemory * 0.97, appsMem + 1.1 * GiB);
  const usedShare = usedMemory / totalMemory;
  const chrome = apps.find((a) => a.binary === "google chrome");
  const insights: Insight[] = [];
  if (usedShare >= 0.9)
    insights.push({
      level: "warn",
      title: "Memory is almost full",
      detail: `${(usedMemory / GiB).toFixed(1)} GB of 16 GB is in use. When memory runs out, the computer moves data to disk and everything slows down.`,
      appKey: null,
    });
  if (chrome)
    insights.push({
      level: usedShare >= 0.8 ? "warn" : "info",
      title: `Google Chrome uses ${(chrome.memory / GiB).toFixed(1)} GB (${Math.round((chrome.memory / totalMemory) * 100)}% of memory)`,
      detail: chrome.tip ?? "",
      appKey: chrome.key,
    });
  if (usedShare >= 0.8)
    insights.push({
      level: "info",
      title: "2.4 GB is swapped to disk",
      detail:
        "Parts of open apps were moved to disk to make room. Switching to them can feel slow. Quitting a large app you don't need frees memory right away.",
      appKey: null,
    });
  if (chrome && chrome.processCount >= 30)
    insights.push({
      level: "info",
      title: `Google Chrome runs ${chrome.processCount} processes`,
      detail:
        "Browsers use one process per tab and extension. Closing tabs is the quickest way to free memory.",
      appKey: chrome.key,
    });
  if (!insights.length)
    insights.push({
      level: "ok",
      title: "Nothing is slowing your computer down",
      detail: `${(usedMemory / GiB).toFixed(1)} GB of 16 GB memory in use and the processor is mostly idle.`,
      appKey: null,
    });

  return {
    machine: {
      totalMemory,
      usedMemory,
      availableMemory: totalMemory - usedMemory,
      totalSwap: 4 * GiB,
      usedSwap: usedShare >= 0.8 ? 2.4 * GiB : 0.2 * GiB,
      cpuCount: 10,
      cpuUsage: 18 + r() * 6,
      processCount: 512,
    },
    apps,
    insights: insights.slice(0, 4),
    takenAt: Math.floor(Date.now() / 1000),
  };
}

export function demoSnapshot(): Snapshot {
  return build();
}

export function demoQuit(key: string): string {
  const spec = SPECS.find((s) => `demo:${s.binary}` === key);
  if (!spec) throw new Error("It has already quit.");
  removed.add(spec.binary);
  return `Asked ${spec.name} to quit. If it has unsaved work, it will ask you first.`;
}
