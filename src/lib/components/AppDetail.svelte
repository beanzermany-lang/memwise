<script lang="ts">
  import type { AppView, Machine } from "$lib/types";
  import { CATEGORY_LABEL, categoryVar } from "$lib/categories";
  import { count, cpuShare, mem } from "$lib/format";
  import { revealLabel } from "$lib/platform";
  import { api } from "$lib/api";

  interface Props {
    app: AppView;
    machine: Machine;
    onquit: (app: AppView) => void;
    onclose: () => void;
  }
  let { app, machine, onquit, onclose }: Props = $props();

  let share = $derived(app.memory / Math.max(machine.totalMemory, 1));
</script>

<section class="detail" aria-labelledby="app-title">
  <div class="top">
    <span class="cat">
      <span class="swatch" style:background="var({categoryVar(app.category)})"></span>
      {CATEGORY_LABEL[app.category]}
    </span>
    <button class="btn quiet mini" onclick={onclose} aria-label="Back to the overview">Back</button>
  </div>
  <h2 id="app-title" title={app.displayName}>{app.displayName}</h2>
  <div class="size">{mem(app.memory)}</div>
  <p class="facts muted">
    {(share * 100).toFixed(share < 0.1 ? 1 : 0)}% of memory, {cpuShare(app.cpu, machine.cpuCount)} of
    the processor<br />
    {count(app.processCount)}
    {app.processCount === 1 ? "process" : "processes"}
  </p>

  {#if app.description}
    <p class="desc">{app.description}</p>
  {:else}
    <p class="desc muted">
      memwise doesn't know this one yet. You can add a short description to processes.toml.
    </p>
  {/if}
  {#if app.tip}
    <p class="tip"><strong>Tip.</strong> {app.tip}</p>
  {/if}

  <div class="actions">
    {#if app.canQuit}
      <button class="btn primary" onclick={() => onquit(app)}>Quit {app.displayName}…</button>
    {/if}
    {#if app.path}
      <button class="btn" onclick={() => app.path && api.reveal(app.path)}>{revealLabel}</button>
    {/if}
  </div>
  {#if !app.canQuit && app.quitBlocked}
    <p class="blocked faint">memwise won't quit this. {app.quitBlocked}</p>
  {/if}

  {#if app.processes.length > 1}
    <h3 class="muted">Processes</h3>
    <ol class="procs">
      {#each app.processes.slice(0, 14) as p (p.pid)}
        <li>
          <span class="p-name" title="{p.name} (PID {p.pid})">{p.name}</span>
          <span class="p-mem">{mem(p.memory)}</span>
        </li>
      {/each}
      {#if app.processCount > 14}
        <li class="faint">and {count(app.processCount - 14)} more</li>
      {/if}
    </ol>
  {/if}
</section>

<style>
  .top {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .cat {
    display: flex;
    align-items: center;
    gap: 7px;
    font-size: var(--fs-s);
    color: var(--text-2);
  }
  h2 {
    margin: 8px 0 0;
    font-size: var(--fs-xl);
    font-weight: 600;
    letter-spacing: -0.015em;
    line-height: 1.15;
    overflow-wrap: anywhere;
  }
  .size {
    font-size: var(--fs-hero);
    font-weight: 600;
    letter-spacing: -0.025em;
    line-height: 1.1;
    margin: 4px 0 6px;
  }
  .facts {
    margin: 0 0 12px;
    font-size: var(--fs-s);
  }
  .desc {
    margin: 0 0 8px;
    max-width: 44ch;
  }
  .tip {
    margin: 0 0 8px;
    padding: 10px 12px;
    border-radius: var(--r-m);
    background: var(--panel);
    font-size: var(--fs-s);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-top: 14px;
  }
  .blocked {
    font-size: var(--fs-s);
    margin: 10px 0 0;
  }
  h3 {
    font-size: var(--fs-s);
    font-weight: 500;
    margin: 20px 0 6px;
  }
  .procs {
    list-style: none;
    margin: 0;
    padding: 0;
    font-size: var(--fs-s);
  }
  .procs li {
    display: flex;
    justify-content: space-between;
    gap: 12px;
    padding: 3px 0;
  }
  .p-name {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .p-mem {
    color: var(--text-2);
    flex: none;
  }
  .mini {
    height: 26px;
    padding: 0 10px;
    font-size: var(--fs-xs);
  }
</style>
