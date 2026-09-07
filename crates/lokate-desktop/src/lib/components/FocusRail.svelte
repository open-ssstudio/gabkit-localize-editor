<script>
  import Icon from './Icon.svelte'
  import { nextManualDisclosureState } from '../utils/manualDisclosure.js'

  export let activeTab = 'home'
  export let role = 'developer'
  export let workspaceOpen = false
  export let collapsed = false
  export let issueCount = 0
  export let issueErrorCount = 0
  export let reviewCount = 0
  export let onNavigate = () => {}
  export let onReview = () => {}
  export let onToggleCollapse = () => {}

  const toolTabs = ['editor', 'formats', 'references', 'json', 'styles', 'sprites']
  let toolsOpen = false
  let toolsSummary = null
  $: toolsActive = toolTabs.includes(activeTab)

  function titleFor(label) {
    return label
  }

  function toggleTools(event) {
    event.preventDefault()
    toolsOpen = nextManualDisclosureState(toolsOpen, 'toggle')
  }

  function handleToolsKeydown(event) {
    if (event.key !== 'Escape' || !toolsOpen || !event.target?.closest?.('.rail-tools')) return
    event.preventDefault()
    event.stopPropagation()
    toolsOpen = nextManualDisclosureState(toolsOpen, 'escape')
    toolsSummary?.focus()
  }
</script>

<svelte:window on:keydown={handleToolsKeydown} />

<aside class="focus-rail" class:collapsed aria-label="Application navigation">
  <div class="rail-top">
    <button class="rail-collapse" type="button" aria-label={collapsed ? 'Expand navigation' : 'Collapse navigation'} title={collapsed ? 'Expand navigation' : 'Collapse navigation'} on:click={onToggleCollapse}>
      <Icon name="panel-left" />
      <span>{collapsed ? 'Expand' : 'Collapse'}</span>
    </button>
  </div>

  <nav class="rail-primary" aria-label="Primary workflow">
    <button class:active={activeTab === 'home'} aria-current={activeTab === 'home' ? 'page' : undefined} title={titleFor('Overview')} on:click={() => onNavigate('home')}>
      <Icon name="home" />
      <span>Overview</span>
    </button>
    <button class:active={activeTab === 'issues'} aria-current={activeTab === 'issues' ? 'page' : undefined} title={titleFor('Quality')} disabled={!workspaceOpen} on:click={() => onNavigate('issues')}>
      <Icon name="quality" />
      <span>Quality</span>
      {#if issueCount}<b class:error={issueErrorCount}>{issueCount}</b>{/if}
    </button>
    <button class:active={activeTab === 'changes'} aria-current={activeTab === 'changes' ? 'page' : undefined} title={titleFor('Review')} disabled={!workspaceOpen || role !== 'developer'} on:click={onReview}>
      <Icon name="review" />
      <span>Review</span>
      {#if reviewCount}<b>{reviewCount}</b>{/if}
    </button>

    <details class="rail-tools" open={toolsOpen}>
      <summary bind:this={toolsSummary} class:active={toolsActive} aria-current={toolsActive ? 'page' : undefined} aria-expanded={toolsOpen} aria-label="Workspace tools" title={titleFor('Tools')} on:click={toggleTools}>
        <Icon name="tools" />
        <span>Tools</span>
        <Icon name="chevron-down" size={13} />
      </summary>
      <div class="rail-tool-list" aria-label="Workspace tools">
        <button class:active={activeTab === 'editor'} aria-current={activeTab === 'editor' ? 'page' : undefined} disabled={!workspaceOpen} on:click={() => onNavigate('editor')}>
          <Icon name="languages" /><span>Translation</span>
        </button>
        {#if role === 'developer'}
          <button class:active={activeTab === 'formats'} aria-current={activeTab === 'formats' ? 'page' : undefined} disabled={!workspaceOpen} on:click={() => onNavigate('formats')}>
            <Icon name="formats" /><span>Formats</span>
          </button>
        {/if}
        <button class:active={activeTab === 'references'} aria-current={activeTab === 'references' ? 'page' : undefined} disabled={!workspaceOpen} on:click={() => onNavigate('references')}>
          <Icon name="references" /><span>References</span>
        </button>
        <button class:active={activeTab === 'json'} aria-current={activeTab === 'json' ? 'page' : undefined} disabled={!workspaceOpen} on:click={() => onNavigate('json')}>
          <Icon name="json" /><span>JSON data</span>
        </button>
        <button class:active={activeTab === 'styles'} aria-current={activeTab === 'styles' ? 'page' : undefined} disabled={!workspaceOpen} on:click={() => onNavigate('styles')}>
          <Icon name="styles" /><span>Style data</span>
        </button>
        <button class:active={activeTab === 'sprites'} aria-current={activeTab === 'sprites' ? 'page' : undefined} disabled={!workspaceOpen} on:click={() => onNavigate('sprites')}>
          <Icon name="sprites" /><span>Sprites</span>
        </button>
      </div>
    </details>
  </nav>

  <div class="rail-bottom">
    <button class:active={activeTab === 'settings'} aria-current={activeTab === 'settings' ? 'page' : undefined} title={titleFor('Settings')} on:click={() => onNavigate('settings')}>
      <Icon name="settings" />
      <span>Settings</span>
    </button>
  </div>
</aside>

<style>
  .focus-rail {
    position: relative;
    z-index: 35;
    display: grid;
    grid-area: rail;
    grid-template-rows: auto minmax(0, 1fr) auto;
    width: var(--focus-rail-width, 176px);
    min-height: 0;
    overflow: visible;
    border: 1px solid var(--precision-divider, var(--stroke-muted));
    border-top: 0;
    border-radius: 0 0 0 var(--radius-panel);
    background: color-mix(in srgb, var(--muted) 9%, var(--chrome-bg));
    color: var(--text);
  }

  .rail-top,
  .rail-bottom {
    padding: 7px;
  }

  .rail-top {
    border-bottom: 1px solid var(--precision-divider, var(--stroke-muted));
  }

  .rail-bottom {
    border-top: 1px solid var(--precision-divider, var(--stroke-muted));
  }

  .rail-primary {
    display: grid;
    align-content: start;
    align-self: stretch;
    gap: 4px;
    width: 100%;
    height: auto;
    min-height: 0;
    overflow: visible;
    border: 0;
    background: transparent;
    margin: 0;
    padding: 7px;
  }

  button,
  summary {
    display: grid;
    grid-template-columns: 20px minmax(0, 1fr) auto;
    align-items: center;
    gap: 9px;
    width: 100%;
    min-height: 34px;
    border: 1px solid transparent;
    border-radius: 6px;
    background: transparent;
    box-shadow: none;
    color: var(--text);
    font-size: 11.5px;
    font-weight: 570;
    padding: 6px 8px;
    text-align: left;
  }

  button:hover:not(:disabled),
  summary:hover {
    border-color: transparent;
    background: color-mix(in srgb, var(--text) 7%, transparent);
    color: var(--button-hover-text);
    transform: none;
  }

  button.active,
  summary.active {
    border-color: transparent;
    background: var(--accent);
    color: var(--accent-contrast);
    box-shadow: none;
  }

  button:focus-visible,
  summary:focus-visible {
    outline: 0;
    border-color: var(--focus);
    box-shadow: var(--focus-ring);
  }

  button:disabled {
    opacity: .48;
  }

  button b {
    min-width: 20px;
    border-radius: 999px;
    background: var(--token-sprite-bg);
    color: var(--token-sprite-text);
    font-size: 9px;
    line-height: 1;
    padding: 4px 5px;
    text-align: center;
  }

  button b.error {
    background: var(--danger-soft);
    color: var(--danger);
  }

  .rail-collapse {
    color: var(--muted);
  }

  details {
    position: relative;
  }

  summary {
    list-style: none;
    cursor: pointer;
  }

  summary::-webkit-details-marker {
    display: none;
  }

  summary :global(.icon-chevron-down) {
    transition: transform 160ms ease;
  }

  details[open] > summary :global(.icon-chevron-down) {
    transform: rotate(180deg);
  }

  .rail-tool-list {
    display: grid;
    gap: 3px;
    margin: 4px 0 2px 14px;
    padding-left: 10px;
    border-left: 1px solid var(--precision-divider, var(--stroke-muted));
  }

  .rail-tools:not([open]) > .rail-tool-list {
    display: none;
  }

  .rail-tool-list button {
    min-height: 32px;
    font-size: 11px;
    padding-top: 5px;
    padding-bottom: 5px;
  }

  .collapsed {
    --focus-rail-width: 56px;
  }

  .collapsed button,
  .collapsed summary {
    grid-template-columns: 20px;
    justify-content: center;
    padding-right: 9px;
    padding-left: 9px;
  }

  .collapsed button > span,
  .collapsed summary > span,
  .collapsed summary :global(.icon-chevron-down),
  .collapsed button b {
    display: none;
  }

  .collapsed .rail-tool-list {
    position: absolute;
    top: 0;
    left: calc(100% + 8px);
    z-index: 80;
    width: 190px;
    margin: 0;
    border: 1px solid var(--precision-divider, var(--stroke-strong));
    border-radius: 8px;
    background: var(--panel);
    box-shadow: 0 12px 30px color-mix(in srgb, var(--edge) 22%, transparent);
    padding: 8px;
  }

  .collapsed .rail-tool-list button {
    grid-template-columns: 20px minmax(0, 1fr);
    justify-content: initial;
  }

  .collapsed .rail-tool-list button > span {
    display: block;
  }

  @media (max-width: 1119px) {
    .focus-rail {
      --focus-rail-width: 56px;
    }

    button,
    summary {
      grid-template-columns: 20px;
      justify-content: center;
      padding-right: 9px;
      padding-left: 9px;
    }

    button > span,
    summary > span,
    summary :global(.icon-chevron-down),
    button b {
      display: none;
    }

    .rail-tool-list {
      position: absolute;
      top: 0;
      left: calc(100% + 8px);
      z-index: 80;
      width: 190px;
      margin: 0;
      border: 1px solid var(--precision-divider, var(--stroke-strong));
      border-radius: 8px;
      background: var(--panel);
      box-shadow: 0 12px 30px color-mix(in srgb, var(--edge) 22%, transparent);
      padding: 8px;
    }

    .rail-tool-list button {
      grid-template-columns: 20px minmax(0, 1fr);
      justify-content: initial;
    }

    .rail-tool-list button > span {
      display: block;
    }
  }
</style>
