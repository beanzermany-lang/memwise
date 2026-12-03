<script lang="ts">
  import type { AppView } from "$lib/types";
  import { api } from "$lib/api";
  import { mem } from "$lib/format";

  interface Props {
    app: AppView;
    onclose: (message: string | null) => void;
  }
  let { app, onclose }: Props = $props();

  let busy = $state(false);
  let error = $state<string | null>(null);
  let cancelBtn = $state<HTMLButtonElement>();

  $effect(() => {
    cancelBtn?.focus();
  });

  async function confirm() {
    busy = true;
    error = null;
    try {
      onclose(await api.quit(app));
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    } finally {
      busy = false;
    }
  }

  function onkeydown(e: KeyboardEvent) {
    if (e.key === "Escape" && !busy) onclose(null);
  }
</script>

<svelte:window {onkeydown} />

<div class="scrim" role="presentation" onclick={() => !busy && onclose(null)}></div>
<div class="dialog" role="dialog" aria-modal="true" aria-labelledby="quit-title">
  <h2 id="quit-title">Quit {app.displayName}?</h2>
  <p>
    memwise asks {app.displayName} to quit, the same as choosing Quit in its own menu. If you have unsaved
    work, it will ask you first. This frees about {mem(app.memory)}.
  </p>
  {#if app.quit === "careful"}
    <p class="careful">
      <strong>It's doing something in the background.</strong>
      {app.description ?? "Quitting it may stop work that's still running."}
    </p>
  {/if}
  {#if error}<p class="error" role="alert">{error}</p>{/if}
  <div class="buttons">
    <button class="btn" bind:this={cancelBtn} onclick={() => onclose(null)} disabled={busy}>
      Cancel
    </button>
    <button class="btn primary" onclick={confirm} disabled={busy}>
      {busy ? "Asking…" : `Quit ${app.displayName}`}
    </button>
  </div>
</div>

<style>
  .scrim {
    position: fixed;
    inset: 0;
    background: rgb(10 14 20 / 0.42);
    z-index: 20;
  }
  .dialog {
    position: fixed;
    z-index: 21;
    left: 50%;
    top: 50%;
    transform: translate(-50%, -50%);
    width: min(500px, calc(100vw - 48px));
    padding: 24px;
    border-radius: var(--r-l);
    background: var(--panel);
    border: 1px solid var(--line);
    box-shadow: var(--shadow-pop);
    animation: rise 160ms ease-out;
  }
  @keyframes rise {
    from {
      opacity: 0;
      transform: translate(-50%, calc(-50% + 8px));
    }
  }
  h2 {
    margin: 0 0 8px;
    font-size: var(--fs-xl);
    font-weight: 600;
    letter-spacing: -0.015em;
  }
  p {
    margin: 0 0 12px;
    color: var(--text-2);
  }
  .careful {
    padding: 10px 12px;
    border-radius: var(--r-m);
    background: var(--panel-2);
    color: var(--text);
    font-size: var(--fs-s);
  }
  .error {
    color: var(--danger);
  }
  .buttons {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    margin-top: 18px;
  }
</style>
