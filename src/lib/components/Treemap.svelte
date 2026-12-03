<script lang="ts">
  import { untrack } from "svelte";
  import { hierarchy, treemap, treemapSquarify, type HierarchyRectangularNode } from "d3-hierarchy";
  import type { AppView, Category, Metric } from "$lib/types";
  import { readCategoryColors, textOn } from "$lib/categories";
  import { cpuShare, mem } from "$lib/format";

  interface Props {
    apps: AppView[];
    metric: Metric;
    cores: number;
    selectedKey: string | null;
    theme: string;
    onselect: (key: string | null) => void;
  }
  let { apps, metric, cores, selectedKey, theme, onselect }: Props = $props();

  /** Tree node: root → apps → processes. */
  interface T {
    id: string;
    label: string;
    value: number;
    appKey: string | null;
    category: Category;
    kind: "root" | "app" | "proc" | "rest" | "smaller";
    children?: T[];
  }
  type N = HierarchyRectangularNode<T>;

  let wrap: HTMLDivElement;
  let canvas: HTMLCanvasElement;
  let width = $state(0);
  let height = $state(0);
  let hovered = $state<N | null>(null);
  let mouse = $state({ x: 0, y: 0 });
  let nodes: N[] = [];
  const HEADER = 20;

  function valueOf(x: { memory: number; cpu: number }) {
    return metric === "memory" ? x.memory : x.cpu;
  }

  function fmt(v: number) {
    return metric === "memory" ? mem(v) : cpuShare(v, cores);
  }

  function buildTree(): T {
    const total = apps.reduce((t, a) => t + valueOf(a), 0);
    const min = total * 0.004;
    const shown: T[] = [];
    let restValue = 0;
    let restCount = 0;
    for (const a of apps) {
      const v = valueOf(a);
      if (v <= 0) continue;
      if (v < min || shown.length >= 60) {
        restValue += v;
        restCount++;
        continue;
      }
      const procs = a.processes.filter((p) => valueOf(p) > 0);
      let children: T[] | undefined;
      if (a.processCount > 1 && procs.length > 1) {
        children = procs.map((p) => ({
          id: `${a.key}#${p.pid}`,
          label: p.name,
          value: valueOf(p),
          appKey: a.key,
          category: a.category,
          kind: "proc" as const,
        }));
        const listed = procs.reduce((t, p) => t + valueOf(p), 0);
        if (v - listed > v * 0.01)
          children.push({
            id: `${a.key}#rest`,
            label: `${a.processCount - procs.length} more processes`,
            value: v - listed,
            appKey: a.key,
            category: a.category,
            kind: "rest",
          });
      }
      shown.push({
        id: a.key,
        label: a.displayName,
        value: v,
        appKey: a.key,
        category: a.category,
        kind: "app",
        children,
      });
    }
    if (restCount)
      shown.push({
        id: "smaller",
        label: `${restCount} smaller apps`,
        value: restValue,
        appKey: null,
        category: "system",
        kind: "smaller",
      });
    return {
      id: "root",
      label: "",
      value: total,
      appKey: null,
      category: "system",
      kind: "root",
      children: shown,
    };
  }

  function layout(w: number, h: number): N[] {
    const root = hierarchy<T>(buildTree(), (d) => d.children ?? null)
      .sum((d) => (d.children?.length ? 0 : Math.max(d.value, 0)))
      .sort((a, b) => (b.value ?? 0) - (a.value ?? 0) || a.data.id.localeCompare(b.data.id));
    return treemap<T>()
      .tile(treemapSquarify.ratio(1.3))
      .size([w, h])
      .paddingInner((n) => (n.depth === 0 ? 3 : 1.5))
      .paddingOuter((n) => (n.depth === 0 ? 0 : 3))
      .paddingTop((n) => {
        if (n.depth === 0) return 0;
        return n.x1 - n.x0 > 70 && n.y1 - n.y0 > HEADER * 2.4 ? HEADER : 3;
      })(root)
      .descendants();
  }

  function fit(ctx: CanvasRenderingContext2D, s: string, max: number): string {
    if (max <= 10) return "";
    if (ctx.measureText(s).width <= max) return s;
    let lo = 0;
    let hi = s.length;
    while (lo < hi) {
      const mid = (lo + hi + 1) >> 1;
      if (ctx.measureText(s.slice(0, mid) + "…").width <= max) lo = mid;
      else hi = mid - 1;
    }
    return lo > 0 ? s.slice(0, lo) + "…" : "";
  }

  function rr(
    ctx: CanvasRenderingContext2D,
    x: number,
    y: number,
    w: number,
    h: number,
    r: number,
  ) {
    ctx.beginPath();
    ctx.roundRect(x, y, Math.max(0, w), Math.max(0, h), Math.max(0, Math.min(r, w / 2, h / 2)));
  }

  function hatch(ctx: CanvasRenderingContext2D, n: N, color: string) {
    ctx.save();
    ctx.beginPath();
    ctx.rect(n.x0, n.y0, n.x1 - n.x0, n.y1 - n.y0);
    ctx.clip();
    ctx.strokeStyle = color;
    ctx.globalAlpha = 0.3;
    for (let x = n.x0 - (n.y1 - n.y0); x < n.x1; x += 6) {
      ctx.beginPath();
      ctx.moveTo(x, n.y1);
      ctx.lineTo(x + (n.y1 - n.y0), n.y0);
      ctx.stroke();
    }
    ctx.restore();
  }

  function draw() {
    if (!canvas || !width || !height) return;
    const dpr = window.devicePixelRatio || 1;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;
    const css = getComputedStyle(wrap);
    const font = css.getPropertyValue("--font");
    const colors = readCategoryColors(wrap);
    const surface = css.getPropertyValue("--surface").trim();
    const frame = css.getPropertyValue("--frame").trim();
    const text = css.getPropertyValue("--text").trim();
    const text2 = css.getPropertyValue("--text-2").trim();
    const focus = css.getPropertyValue("--focus").trim();

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.fillStyle = surface;
    ctx.fillRect(0, 0, width, height);
    ctx.textBaseline = "middle";

    for (const n of nodes) {
      if (n.depth === 0) continue;
      const w = n.x1 - n.x0;
      const h = n.y1 - n.y0;
      if (w < 0.5 || h < 0.5) continue;
      const d = n.data;
      const fill = d.kind === "smaller" ? colors.system : colors[d.category];
      if (n.children?.length) {
        ctx.fillStyle = frame;
        rr(ctx, n.x0, n.y0, w, h, 5);
        ctx.fill();
        if (w > 70 && h > HEADER * 2.4) {
          ctx.font = `600 12px ${font}`;
          ctx.fillStyle = text;
          const v = fmt(n.value ?? 0);
          ctx.textAlign = "right";
          ctx.fillStyle = text2;
          ctx.font = `400 11.5px ${font}`;
          ctx.fillText(v, n.x1 - 7, n.y0 + HEADER / 2 + 1);
          const vw = ctx.measureText(v).width;
          ctx.textAlign = "left";
          ctx.fillStyle = text;
          ctx.font = `600 12px ${font}`;
          ctx.fillText(fit(ctx, d.label, w - 22 - vw), n.x0 + 7, n.y0 + HEADER / 2 + 1);
        }
      } else {
        ctx.fillStyle = fill;
        rr(ctx, n.x0, n.y0, w, h, n.depth === 1 ? 4 : 2.5);
        ctx.fill();
        if (d.kind === "smaller" || d.kind === "rest") hatch(ctx, n, surface);
        // Labels: on app tiles, and on process tiles big enough to read.
        const big = n.depth === 1 ? w > 60 && h > 30 : w > 90 && h > 36;
        if (big) {
          ctx.fillStyle = textOn(fill);
          ctx.font = `${n.depth === 1 ? 600 : 500} 12px ${font}`;
          ctx.fillText(fit(ctx, d.label, w - 14), n.x0 + 7, n.y0 + 13);
          ctx.globalAlpha = 0.82;
          ctx.font = `400 11.5px ${font}`;
          ctx.fillText(fmt(n.value ?? 0), n.x0 + 7, n.y0 + 28);
          ctx.globalAlpha = 1;
        }
      }
    }

    const outline = (n: N | undefined | null, color: string, lw: number) => {
      if (!n) return;
      ctx.strokeStyle = color;
      ctx.lineWidth = lw;
      rr(ctx, n.x0 + lw / 2, n.y0 + lw / 2, n.x1 - n.x0 - lw, n.y1 - n.y0 - lw, 5);
      ctx.stroke();
    };
    outline(hovered, text, 1.5);
    if (selectedKey)
      outline(
        nodes.find((n) => n.depth === 1 && n.data.appKey === selectedKey),
        focus,
        2.5,
      );
  }

  $effect(() => {
    void apps;
    void metric;
    if (!width || !height) return;
    nodes = layout(width, height);
    // Keep the hovered tile across updates without making this effect
    // depend on (and re-trigger) `hovered`.
    untrack(() => {
      if (hovered) hovered = nodes.find((n) => n.data.id === hovered?.data.id) ?? null;
      draw();
    });
  });

  $effect(() => {
    void hovered;
    void selectedKey;
    void theme;
    draw();
  });

  $effect(() => {
    const ro = new ResizeObserver(([e]) => {
      width = Math.floor(e.contentRect.width);
      height = Math.floor(e.contentRect.height);
      const dpr = window.devicePixelRatio || 1;
      canvas.width = width * dpr;
      canvas.height = height * dpr;
    });
    ro.observe(wrap);
    return () => ro.disconnect();
  });

  function hit(x: number, y: number): N | null {
    for (let i = nodes.length - 1; i >= 0; i--) {
      const n = nodes[i];
      if (n.depth > 0 && x >= n.x0 && x <= n.x1 && y >= n.y0 && y <= n.y1) return n;
    }
    return null;
  }

  function pos(e: MouseEvent) {
    const r = canvas.getBoundingClientRect();
    return { x: e.clientX - r.left, y: e.clientY - r.top };
  }

  function onmove(e: MouseEvent) {
    const p = pos(e);
    mouse = p;
    const n = hit(p.x, p.y);
    if (n !== hovered) hovered = n;
  }

  function onclick(e: MouseEvent) {
    const p = pos(e);
    onselect(hit(p.x, p.y)?.data.appKey ?? null);
  }

  let tip = $derived.by(() => {
    if (!hovered) return null;
    const d = hovered.data;
    const app = d.appKey ? apps.find((a) => a.key === d.appKey) : null;
    return {
      title: d.label,
      value: fmt(hovered.value ?? 0),
      sub: d.kind === "proc" || d.kind === "rest" ? app?.displayName : null,
      count: d.kind === "app" && app ? app.processCount : 0,
      left: Math.min(mouse.x + 16, Math.max(0, width - 250)),
      top: mouse.y + 18 > height - 84 ? mouse.y - 86 : mouse.y + 18,
    };
  });
</script>

<div class="wrap" bind:this={wrap}>
  <!-- The list in the side panel is the keyboard and screen-reader path. -->
  <!-- svelte-ignore a11y_no_static_element_interactions, a11y_click_events_have_key_events -->
  <canvas
    bind:this={canvas}
    style:width="{width}px"
    style:height="{height}px"
    aria-hidden="true"
    onmousemove={onmove}
    onmouseleave={() => (hovered = null)}
    {onclick}
  ></canvas>
  {#if tip}
    <div class="tip" style:left="{tip.left}px" style:top="{tip.top}px">
      <div class="t-title">{tip.title}</div>
      {#if tip.sub}<div class="faint">in {tip.sub}</div>{/if}
      <div class="t-value">
        {tip.value}
        {#if tip.count > 1}<span class="faint">in {tip.count} processes</span>{/if}
      </div>
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
    width: 100%;
    height: 100%;
    min-height: 0;
    overflow: hidden;
    border-radius: var(--r-l);
    background: var(--surface);
  }
  canvas {
    display: block;
  }
  .tip {
    position: absolute;
    pointer-events: none;
    min-width: 170px;
    max-width: 260px;
    padding: 9px 11px;
    border-radius: var(--r-m);
    background: var(--panel);
    border: 1px solid var(--line);
    box-shadow: var(--shadow-pop);
    font-size: var(--fs-s);
    line-height: 1.35;
    z-index: 5;
  }
  .t-title {
    font-weight: 600;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .t-value {
    margin-top: 2px;
  }
</style>
