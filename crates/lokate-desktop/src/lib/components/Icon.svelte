<script>
  export let name
  export let size = 16
</script>

<svg
  class="icon icon-{name}"
  width={size}
  height={size}
  viewBox="0 0 16 16"
  fill="none"
  stroke="currentColor"
  stroke-width="1.75"
  stroke-linecap="round"
  stroke-linejoin="round"
  aria-hidden="true"
  focusable="false"
>
  {#if name === 'chevron-left'}
    <path d="m10 3.75-4.25 4.25L10 12.25" />
  {:else if name === 'chevron-right'}
    <path d="m6 3.75 4.25 4.25L6 12.25" />
  {:else if name === 'chevron-down'}
    <path d="m3.75 6 4.25 4.25L12.25 6" />
  {:else if name === 'search'}
    <circle cx="7" cy="7" r="3.75" />
    <path d="m10 10 3 3" />
  {:else if name === 'close'}
    <path d="m3.5 3.5 9 9M12.5 3.5l-9 9" />
  {:else if name === 'undo'}
    <path d="M6.25 4.25 2.75 7.5 6.25 11" />
    <path d="M3.25 7.5h5.1a4.4 4.4 0 0 1 4.4 4.4" />
  {:else if name === 'redo'}
    <path d="m9.75 4.25 3.5 3.25-3.5 3.5" />
    <path d="M12.75 7.5h-5.1a4.4 4.4 0 0 0-4.4 4.4" />
  {:else if name === 'refresh'}
    <path d="M13.25 5.75A5.5 5.5 0 0 0 3.5 4.5L2.25 6" />
    <path d="M2.25 2.75V6H5.5" />
    <path d="M2.75 10.25A5.5 5.5 0 0 0 12.5 11.5l1.25-1.5" />
    <path d="M13.75 13.25V10H10.5" />
  {:else if name === 'home'}
    <path d="m2.5 7 5.5-4.5L13.5 7" />
    <path d="M4 6.25v7.25h8V6.25M6.5 13.5V9h3v4.5" />
  {:else if name === 'languages'}
    <path d="M2.5 3.25h6M5.5 2v1.25c0 3.25-1.2 5.5-3.5 7" />
    <path d="M3.5 6.75c1.05 1.35 2.4 2.5 4.15 3.4M9 13.5l2.25-6 2.25 6M9.75 11.5h3" />
  {:else if name === 'quality'}
    <path d="M8 2.25 13 4v3.6c0 3.05-1.85 5.1-5 6.15-3.15-1.05-5-3.1-5-6.15V4L8 2.25Z" />
    <path d="m5.5 8 1.5 1.5L10.75 6" />
  {:else if name === 'review'}
    <path d="M2.5 4.25h7M2.5 8h5M2.5 11.75h7" />
    <path d="m10.25 9.5 1.25 1.25 2.25-2.5" />
  {:else if name === 'tools'}
    <path d="M9.2 2.5a3.2 3.2 0 0 0 3.9 3.9l-5.9 5.9a1.75 1.75 0 0 1-2.5-2.45l5.9-5.9a3.2 3.2 0 0 0-1.4-1.45Z" />
  {:else if name === 'settings'}
    <circle cx="8" cy="8" r="2.2" />
    <path d="M8 1.75v1.2M8 13.05v1.2M1.75 8h1.2M13.05 8h1.2M3.6 3.6l.85.85M11.55 11.55l.85.85M12.4 3.6l-.85.85M4.45 11.55l-.85.85" />
  {:else if name === 'panel-left'}
    <rect x="2" y="2.5" width="12" height="11" rx="1.5" />
    <path d="M5.5 2.5v11M8.5 6 10.5 8l-2 2" />
  {:else if name === 'formats'}
    <path d="M3 2.5h10v11H3zM5.5 5.25h5M5.5 8h3.5M5.5 10.75h4.25" />
  {:else if name === 'file'}
    <path d="M4 2.25h5l3 3v8.5H4z" />
    <path d="M9 2.25v3h3M6 8h4M6 10.5h4" />
  {:else if name === 'references'}
    <path d="M6.5 5.25 8.25 3.5a2.5 2.5 0 0 1 3.5 3.5L10 8.75M9.5 10.75 7.75 12.5A2.5 2.5 0 0 1 4.25 9L6 7.25M6 10l4-4" />
  {:else if name === 'json'}
    <path d="M6 2.5c-1.25 0-2 .75-2 2v1.25c0 1-.5 1.75-1.5 2.25 1 .5 1.5 1.25 1.5 2.25v1.25c0 1.25.75 2 2 2M10 2.5c1.25 0 2 .75 2 2v1.25c0 1 .5 1.75 1.5 2.25-1 .5-1.5 1.25-1.5 2.25v1.25c0 1.25-.75 2-2 2" />
  {:else if name === 'styles'}
    <path d="M3 3h10v3H3zM3 8h6v5H3zM11 8h2v5h-2z" />
    <path d="M5 4.5h3M5 10.5h2" />
  {:else if name === 'sprites'}
    <rect x="2.25" y="2.5" width="11.5" height="11" rx="1.5" />
    <circle cx="5.25" cy="5.5" r="1" />
    <path d="m3.5 11 2.75-2.75 1.9 1.9 1.6-1.65 2.75 2.75" />
  {/if}
</svg>
