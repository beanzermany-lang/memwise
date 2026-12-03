<script lang="ts">
  import type { AppView, Category, Machine } from "$lib/types";
  import { CATEGORIES, CATEGORY_LABEL, categoryVar } from "$lib/categories";
  import { mem } from "$lib/format";

  let { machine, apps }: { machine: Machine; apps: AppView[] } = $props();

  // Memory per category, as a share of the machine's total memory.
  let parts = $derived.by(() => {
    const total = Math.max(machine.totalMemory, 1);
    const by = new Map<Category, number>();
    for (const a of apps) by.set(a.category, (by.get(a.category) ?? 0) + a.memory);
    const sumApps = [...by.values()].reduce((t, v) => t + v, 0);
    // Apps' resident memory can exceed "used" (shared pages); scale to fit.
    const scale = sumApps > machine.usedMemory ? machine.usedMemory / sumApps : 1;
    return CATEGORIES.filter((c) => (by.get(c) ?? 0) > 0).map((c) => ({
      c,
      share: ((by.get(c) ?? 0) * scale) / total,
      bytes: by.get(c) ?? 0,
    }));
  });
  let usedShare = $derived(machine.usedMemory / Math.max(machine.totalMemory, 1));
  let state = $derived(usedShare >= 0.9 ? "full" : usedShare >= 0.75 ? "busy" : "fine");
</script>

<section class="bar-wrap" aria-label="Memory in use">
  <div class="numbers">
    <div class="used">
      <span class="big">{mem(machine.usedMemory)}</span>
      <span class="muted">of {mem(machine.totalMemory)} memory in use</span>
      {#if state === "full"}<span class="pill warn">Almost full</span>
      {:else if state === "busy"}<span class="pill">Busy</span>{/if}
    </div>
    <dl class="side">
      <div>
        <dt class="faint">Processor</dt>
        <dd>{machine.cpuUsage.toFixed(0)}%</dd>
      </div>
      <div>
        <dt class="faint" title="Memory moved to disk to make room">Swapped to disk</dt>
        <dd>{mem(machine.usedSwap)}</dd>
      </div>
      <div>
        <dt class="faint">Processes</dt>
        <dd>{machine.processCount}</dd>
      </div>
    </dl>
  </div>
  <div class="bar" role="img" aria-label="Memory by kind of app">
    {#each parts as p (p.c)}
      <span
        class="seg"
        style:width="{p.share * 100}%"
        style:background="var({categoryVar(p.c)})"
        title="{CATEGORY_LABEL[p.c]}: {mem(p.bytes)}"
      ></span>
    {/each}
  </div>
</section>

<style>
  .bar-wrap {
    padding: 4px 6px 14px;
  }
  .numbers {
    display: flex;
    align-items: flex-end;
    justify-content: space-between;
    gap: 24px;
    margin-bottom: 10px;
  }
  .used {
    display: flex;
    align-items: baseline;
    gap: 10px;
    flex-wrap: wrap;
  }
  .big {
    font-size: var(--fs-hero);
    font-weight: 600;
    letter-spacing: -0.025em;
    line-height: 1;
  }
  .pill {
    font-size: var(--fs-xs);
    font-weight: 600;
    padding: 2px 8px;
    border-radius: 999px;
    border: 1px solid var(--line);
    color: var(--text-2);
    align-self: center;
  }
  .pill.warn {
    color: var(--danger);
    border-color: var(--danger);
  }
  .side {
    display: flex;
    gap: 28px;
    margin: 0;
  }
  dt {
    font-size: var(--fs-xs);
  }
  dd {
    margin: 0;
    font-size: var(--fs-l);
    font-weight: 500;
  }
  .bar {
    display: flex;
    gap: 2px;
    height: 12px;
    border-radius: 6px;
    background: var(--frame);
    overflow: hidden;
  }
  .seg {
    display: block;
    height: 100%;
    min-width: 2px;
    transition: width 400ms ease;
  }
  .seg:first-child {
    border-radius: 6px 0 0 6px;
  }
</style>
