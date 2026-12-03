<script lang="ts">
  import "../app.css";
  import { onMount } from "svelte";
  import { api } from "$lib/api";
  import type { AppView, Metric, Snapshot } from "$lib/types";
  import { CATEGORIES, CATEGORY_LABEL, categoryVar } from "$lib/categories";
  import { cpuShare, mem } from "$lib/format";
  import Logo from "$lib/components/Logo.svelte";
  import MemoryBar from "$lib/components/MemoryBar.svelte";
  import Treemap from "$lib/components/Treemap.svelte";
  import Insights from "$lib/components/Insights.svelte";
  import AppDetail from "$lib/components/AppDetail.svelte";
  import ConfirmQuit from "$lib/components/ConfirmQuit.svelte";

  const INTERVAL = 2000;

  let snap = $state<Snapshot | null>(null);
  let error = $state<string | null>(null);
  let paused = $state(false);
  let metric = $state<Metric>("memory");
  let selectedKey = $state<string | null>(null);
  let confirm = $state<AppView | null>(null);
  let toast = $state<string | null>(null);
  let theme = $state("system");
  let timer: ReturnType<typeof setTimeout> | null = null;
  let toastTimer: ReturnType<typeof setTimeout> | null = null;

  async function poll() {
    timer = null;
    try {
      snap = await api.snapshot();
      error = null;
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
    schedule();
  }

  function schedule() {
    if (timer || paused || document.hidden) return;
    timer = setTimeout(poll, INTERVAL);
  }

  function setPaused(v: boolean) {
    paused = v;
    if (v && timer) {
      clearTimeout(timer);
      timer = null;
    } else if (!v) poll();
  }

  onMount(() => {
    theme = localStorage.getItem("theme") ?? "system";
    metric = localStorage.getItem("metric") === "cpu" ? "cpu" : "memory";
    applyTheme();
    poll();
    const vis = () => {
      if (!document.hidden && !paused && !timer) poll();
    };
    document.addEventListener("visibilitychange", vis);
    return () => {
      document.removeEventListener("visibilitychange", vis);
      if (timer) clearTimeout(timer);
    };
  });

  function applyTheme() {
    const root = document.documentElement;
    if (theme === "system") root.removeAttribute("data-theme");
    else root.setAttribute("data-theme", theme);
  }

  function cycleTheme() {
    theme = theme === "system" ? "dark" : theme === "dark" ? "light" : "system";
    localStorage.setItem("theme", theme);
    applyTheme();
  }

  function setMetric(m: Metric) {
    metric = m;
    localStorage.setItem("metric", m);
  }

  function showToast(msg: string) {
    toast = msg;
    if (toastTimer) clearTimeout(toastTimer);
    toastTimer = setTimeout(() => (toast = null), 6000);
  }

  function closeConfirm(message: string | null) {
    confirm = null;
    if (message) {
      showToast(message);
      selectedKey = null;
      poll();
    }
  }

  let selected = $derived(snap?.apps.find((a) => a.key === selectedKey) ?? null);
  let ranked = $derived.by(() => {
    if (!snap) return [];
    const v = (a: AppView) => (metric === "memory" ? a.memory : a.cpu);
    return [...snap.apps].sort((a, b) => v(b) - v(a)).slice(0, 10);
  });

  function onkeydown(e: KeyboardEvent) {
    if (confirm) return;
    const target = e.target as HTMLElement;
    if (target.closest("button, input, select")) return;
    if (e.key === " ") {
      e.preventDefault();
      setPaused(!paused);
    } else if (e.key === "m") setMetric("memory");
    else if (e.key === "c") setMetric("cpu");
    else if (e.key === "Escape") selectedKey = null;
  }
</script>

<svelte:window {onkeydown} />

<div class="app">
  <header class="top" data-tauri-drag-region>
    <div class="brand" data-tauri-drag-region>
      <Logo />
      <span class="word">memwise</span>
      {#if api.demo}<span class="demo faint" title="Running in a browser with sample data">
          sample data
        </span>{/if}
    </div>

    <div class="seg" role="radiogroup" aria-label="Size tiles by">
      <button
        role="radio"
        aria-checked={metric === "memory"}
        class:active={metric === "memory"}
        title="Size by memory (M)"
        onclick={() => setMetric("memory")}
      >
        Memory
      </button>
      <button
        role="radio"
        aria-checked={metric === "cpu"}
        class:active={metric === "cpu"}
        title="Size by processor use (C)"
        onclick={() => setMetric("cpu")}
      >
        Processor
      </button>
    </div>

    <div class="right">
      <button
        class="btn quiet live"
        class:paused
        onclick={() => setPaused(!paused)}
        title="Pause or resume updates (Space)"
      >
        <span class="dot" aria-hidden="true"></span>{paused ? "Paused" : "Live"}
      </button>
      <button class="btn quiet theme" onclick={cycleTheme} aria-label="Theme: {theme}">
        {theme === "dark" ? "Dark" : theme === "light" ? "Light" : "Auto"}
      </button>
    </div>
  </header>

  <main>
    {#if error && !snap}
      <div class="state">
        <h1>memwise can't read this computer's processes</h1>
        <p class="muted">{error}</p>
        <button class="btn" onclick={poll}>Try again</button>
      </div>
    {:else if !snap}
      <div class="state muted">Reading processes…</div>
    {:else}
      <div class="layout">
        <div class="mainCol">
          <MemoryBar machine={snap.machine} apps={snap.apps} />
          <div class="map">
            <Treemap
              apps={snap.apps}
              {metric}
              cores={snap.machine.cpuCount}
              {selectedKey}
              {theme}
              onselect={(k) => (selectedKey = k)}
            />
          </div>
          <ul class="legend" aria-label="Colour legend">
            {#each CATEGORIES as c (c)}
              <li>
                <span class="swatch" style:background="var({categoryVar(c)})"
                ></span>{CATEGORY_LABEL[c]}
              </li>
            {/each}
          </ul>
        </div>

        <aside class="side">
          {#if selected}
            <AppDetail
              app={selected}
              machine={snap.machine}
              onquit={(a) => (confirm = a)}
              onclose={() => (selectedKey = null)}
            />
          {:else}
            <Insights insights={snap.insights} onselect={(k) => (selectedKey = k)} />
            <section class="list">
              <h2>{metric === "memory" ? "Most memory" : "Most processor"}</h2>
              <ol>
                {#each ranked as a (a.key)}
                  <li>
                    <button class="row" onclick={() => (selectedKey = a.key)}>
                      <span class="swatch" style:background="var({categoryVar(a.category)})"></span>
                      <span class="r-name">{a.displayName}</span>
                      <span class="r-val">
                        {metric === "memory"
                          ? mem(a.memory)
                          : cpuShare(a.cpu, snap.machine.cpuCount)}
                      </span>
                    </button>
                  </li>
                {/each}
              </ol>
            </section>
          {/if}
          {#if error}<p class="stale faint">Couldn't refresh: {error}</p>{/if}
        </aside>
      </div>
    {/if}
  </main>
</div>

{#if confirm}
  <ConfirmQuit app={confirm} onclose={closeConfirm} />
{/if}

{#if toast}
  <div class="toast" role="status">{toast}</div>
{/if}

<style>
  .app {
    display: grid;
    grid-template-rows: 54px minmax(0, 1fr);
    height: 100vh;
  }
  .top {
    display: grid;
    grid-template-columns: 1fr auto 1fr;
    align-items: center;
    gap: 16px;
    padding: 0 14px 0 18px;
  }
  .brand {
    display: flex;
    align-items: center;
    gap: 9px;
  }
  .word {
    font-weight: 600;
    font-size: 15px;
    letter-spacing: -0.01em;
  }
  .demo {
    font-size: var(--fs-xs);
    border: 1px solid var(--line);
    border-radius: 999px;
    padding: 1px 8px;
  }
  .seg {
    display: flex;
    gap: 2px;
    padding: 3px;
    border-radius: 10px;
    background: var(--frame);
  }
  .seg button {
    border: 0;
    background: none;
    padding: 5px 14px;
    border-radius: 7px;
    color: var(--text-2);
    font-weight: 500;
    font-size: var(--fs-s);
    cursor: pointer;
  }
  .seg button.active {
    background: var(--panel);
    color: var(--text);
    box-shadow: 0 1px 2px rgb(0 0 0 / 0.08);
  }
  .right {
    display: flex;
    justify-content: flex-end;
    gap: 4px;
  }
  .live .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--ok);
    animation: pulse 2s ease-in-out infinite;
  }
  .live.paused .dot {
    background: var(--text-3);
    animation: none;
  }
  @keyframes pulse {
    50% {
      opacity: 0.35;
    }
  }
  .theme {
    min-width: 58px;
    justify-content: center;
  }
  main {
    min-height: 0;
  }
  .state {
    display: grid;
    place-content: center;
    justify-items: start;
    gap: 8px;
    height: 100%;
    padding: 32px;
  }
  .state h1 {
    margin: 0;
    font-size: var(--fs-xl);
  }
  .layout {
    display: grid;
    grid-template-columns: minmax(0, 1fr) 320px;
    gap: 16px;
    height: 100%;
    padding: 0 14px 14px;
    min-height: 0;
  }
  .mainCol {
    display: grid;
    grid-template-rows: auto minmax(0, 1fr) auto;
    gap: 10px;
    min-height: 0;
  }
  .map {
    min-height: 0;
  }
  .legend {
    display: flex;
    flex-wrap: wrap;
    gap: 4px 16px;
    list-style: none;
    margin: 0;
    padding: 0 2px;
    font-size: var(--fs-xs);
    color: var(--text-2);
  }
  .legend li {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .side {
    min-height: 0;
    overflow-y: auto;
    padding: 6px 2px 0 0;
    display: flex;
    flex-direction: column;
    gap: 22px;
  }
  .list h2 {
    font-size: var(--fs-s);
    font-weight: 600;
    color: var(--text-2);
    margin: 0 0 6px;
  }
  .list ol {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  .row {
    display: grid;
    grid-template-columns: 10px minmax(0, 1fr) auto;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 6px 8px;
    border: 0;
    border-radius: var(--r-s);
    background: none;
    text-align: left;
    cursor: pointer;
    font-size: var(--fs-s);
  }
  .row:hover {
    background: var(--panel);
  }
  .r-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .r-val {
    color: var(--text-2);
  }
  .stale {
    font-size: var(--fs-xs);
  }
  .toast {
    position: fixed;
    left: 50%;
    bottom: 22px;
    transform: translateX(-50%);
    max-width: min(560px, calc(100vw - 40px));
    padding: 10px 16px;
    border-radius: var(--r-m);
    background: var(--ink);
    color: var(--on-ink);
    font-size: var(--fs-s);
    box-shadow: var(--shadow-pop);
    z-index: 30;
  }
</style>
