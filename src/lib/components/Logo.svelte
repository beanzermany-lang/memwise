<script lang="ts">
  let { size = 22 }: { size?: number } = $props();
</script>

<!-- A treemap shaped like a memory module. -->
<svg width={size} height={size} viewBox="0 0 32 32" aria-hidden="true">
  <rect x="2" y="3" width="17" height="12" rx="3" fill="var(--c-app)" />
  <rect x="21" y="3" width="9" height="12" rx="3" fill="var(--c-background)" />
  <rect x="2" y="17" width="28" height="8" rx="3" fill="var(--c-browser)" />
  <rect x="4" y="27" width="3" height="3" rx="1" fill="var(--text-3)" />
  <rect x="9" y="27" width="3" height="3" rx="1" fill="var(--text-3)" />
  <rect x="20" y="27" width="3" height="3" rx="1" fill="var(--text-3)" />
  <rect x="25" y="27" width="3" height="3" rx="1" fill="var(--text-3)" />
</svg>
