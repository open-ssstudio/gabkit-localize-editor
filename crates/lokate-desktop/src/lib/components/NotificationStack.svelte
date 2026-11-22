<script>
  import { createEventDispatcher } from 'svelte'

  export let notifications = []
  export let persistentNotice = null
  export let persistentBusy = false

  const dispatch = createEventDispatcher()

  function noticeLead(reason) {
    if (reason === 'missing_file') return 'This workspace does not have a .lokate/.gitignore file.'
    if (reason === 'invalid_or_unreadable') return 'GabKit Localize Editor could not verify this workspace’s .lokate/.gitignore file.'
    return 'This workspace’s .lokate/.gitignore file is incomplete.'
  }

  function noticeAction(reason) {
    if (reason === 'missing_file') return 'Select OK to add this file now.'
    return 'Review and merge the suggested rules manually; the editor will not overwrite an existing file.'
  }
</script>

<div class="notification-stack" role="region" aria-label="Notifications" aria-live="polite" aria-relevant="additions text">
  {#if persistentNotice}
    <article class="toast warning gitignore-notice" role="status" aria-labelledby="gitignore-notice-title" aria-describedby="gitignore-notice-description">
      <div class="gitignore-notice-heading">
        <span>Workspace protection</span>
        <strong id="gitignore-notice-title">Protect local editor files from Git</strong>
      </div>
      <p id="gitignore-notice-description">
        {noticeLead(persistentNotice.reason)} {noticeAction(persistentNotice.reason)} The rules keep local caches, snapshots, exchange files, databases, and AI credentials out of Git while history, releases, glossary, context, and drafts remain trackable.
      </p>
      <code class="gitignore-notice-path">{persistentNotice.path}</code>
      <pre aria-label="Suggested .lokate/.gitignore contents"><code>{persistentNotice.suggested_contents}</code></pre>
      <div class="gitignore-notice-actions">
        <button type="button" class="primary" disabled={persistentBusy} aria-busy={persistentBusy} on:click={() => dispatch('confirmPersistent')}>
          {persistentBusy ? 'Adding…' : 'OK'}
        </button>
      </div>
    </article>
  {/if}
  {#each notifications as item (item.id)}
    <button class="toast {item.kind}" aria-label={`Dismiss ${item.kind}: ${item.message}`} on:click={() => dispatch('remove', item.id)}>
      <span>{item.kind}</span>
      <strong>{item.message}</strong>
    </button>
  {/each}
</div>
