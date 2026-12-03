<script lang="ts">
  import type { Insight } from "$lib/types";

  let { insights, onselect }: { insights: Insight[]; onselect: (key: string) => void } = $props();

  const MARK: Record<Insight["level"], string> = { warn: "!", info: "i", ok: "✓" };
  const LABEL: Record<Insight["level"], string> = {
    warn: "Slowing things down",
    info: "Worth knowing",
    ok: "All good",
  };
</script>

<section class="insights" aria-labelledby="why-title">
  <h2 id="why-title">Why it might be slow</h2>
  <ul>
    {#each insights as ins, i (i)}
      <li class={ins.level}>
        <span class="mark" aria-label={LABEL[ins.level]}>{MARK[ins.level]}</span>
        <div>
          {#if ins.appKey}
            <button class="title link" onclick={() => ins.appKey && onselect(ins.appKey)}>
              {ins.title}
            </button>
          {:else}
            <p class="title">{ins.title}</p>
          {/if}
          <p class="detail muted">{ins.detail}</p>
        </div>
      </li>
    {/each}
  </ul>
</section>

<style>
  h2 {
    font-size: var(--fs-s);
    font-weight: 600;
    color: var(--text-2);
    margin: 0 0 8px;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    gap: 12px;
  }
  li {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr);
    gap: 10px;
    align-items: start;
  }
  .mark {
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    border-radius: 50%;
    font-size: 12px;
    font-weight: 700;
    margin-top: 1px;
    color: var(--on-ink);
    background: var(--text-3);
  }
  .warn .mark {
    background: var(--danger);
  }
  .ok .mark {
    background: var(--ok);
  }
  .title {
    margin: 0;
    font-weight: 600;
    font-size: var(--fs-m);
    text-align: left;
  }
  .link {
    border: 0;
    background: none;
    padding: 0;
    cursor: pointer;
    text-decoration: underline;
    text-decoration-color: var(--line);
    text-underline-offset: 3px;
  }
  .link:hover {
    text-decoration-color: var(--text-2);
  }
  .detail {
    margin: 2px 0 0;
    font-size: var(--fs-s);
  }
</style>
