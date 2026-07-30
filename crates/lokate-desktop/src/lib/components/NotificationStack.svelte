<script>
  import { createEventDispatcher } from 'svelte'

  export let notifications = []

  const dispatch = createEventDispatcher()
</script>

<div class="notification-stack" aria-live="polite">
  {#each notifications as item (item.id)}
    <button class="toast {item.kind}" aria-label={`Dismiss ${item.kind}: ${item.message}`} on:click={() => dispatch('remove', item.id)}>
      <span>{item.kind}</span>
      <strong>{item.message}</strong>
    </button>
  {/each}
</div>
