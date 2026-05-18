<script>
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { open } from '@tauri-apps/plugin-dialog'

  const storedTheme = typeof localStorage !== 'undefined' ? localStorage.getItem('lokate-theme') : null
  let workspace = ''
  let theme = storedTheme === 'light' ? 'light' : 'dark'
  let role = 'developer'
  let tab = 'editor'
  let state = null
  let tables = []
  let selectedTable = ''
  let selectedLanguage = ''
  let rows = []
  let selectedRow = null
  let draftKey = ''
  let draftId = ''
  let draftValue = ''
  let preview = null
  let refs = null
  let rowRefs = null
  let status = 'Todo'
  let comment = ''
  let context = ''
  let query = ''
  let tableQuery = ''
  let packagePath = ''
  let log = 'Open a workspace path to begin.'
  let rawMode = true
  let busy = false
  let collapsedCategories = {}
  let leftWidth = 300
  let rightWidth = 430

  $: visibleTables = tables.filter((table) => {
    const roleOk = role === 'developer' || table.is_translator
    const q = tableQuery.trim().toLowerCase()
    const text = `${table.key} ${table.path || ''} ${table.output || ''}`.toLowerCase()
    return roleOk && (!q || text.includes(q))
  })
  $: tableCategories = groupTablesByCategory(visibleTables)
  $: activeTable = tables.find((table) => table.key === selectedTable)
  $: languages = activeTable?.languages || state?.languages || []
  $: sourceLanguage = state?.source_language || languages[0] || ''
  $: canEditStructure = role === 'developer'
  $: canEditText = role === 'developer' || activeTable?.is_translator
  $: isFormatTable = activeTable?.is_format
  $: editableValue = isFormatTable ? selectedRow?.format || '' : selectedRow?.values?.[selectedLanguage] || ''
  $: filteredRows = rows.filter((row) => {
    const q = query.trim().toLowerCase()
    return !q || row.key.toLowerCase().includes(q) || (row.id || '').toLowerCase().includes(q)
  })
  $: layoutStyle = `grid-template-columns: ${leftWidth}px 6px minmax(380px, 1fr) 6px ${rightWidth}px`
  $: issueGroups = groupIssues(state?.validation?.diagnostics || [])
  $: referenceStats = {
    edges: refs?.edges?.length || 0,
    broken: refs?.broken?.length || 0,
    unused: refs?.unused?.length || 0,
    cycles: refs?.cycles?.length || 0
  }
  $: applyTheme(theme)

  onMount(() => {
    applyTheme(theme)
  })

  function applyTheme(nextTheme) {
    if (typeof document === 'undefined') return
    document.documentElement.dataset.theme = nextTheme
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem('lokate-theme', nextTheme)
    }
  }

  function toggleTheme() {
    theme = theme === 'dark' ? 'light' : 'dark'
  }

  async function run(action) {
    busy = true
    try {
      await action()
    } catch (error) {
      log = String(error)
    } finally {
      busy = false
    }
  }

  async function openWorkspace(pathToOpen = workspace) {
    if (!pathToOpen) {
      log = 'Choose a workspace folder first.'
      return
    }
    await run(async () => {
      workspace = pathToOpen
      state = await invoke('open_workspace', { path: pathToOpen })
      tables = state.tables.filter((table) => !table.is_resource)
      const firstTable = tables.find((table) => role === 'developer' || table.is_translator) || tables[0]
      selectedTable = firstTable?.key || ''
      selectedLanguage = firstTable?.languages?.[1] || firstTable?.languages?.[0] || state.source_language || ''
      await loadRows()
      log = `Opened ${pathToOpen}`
    })
  }

  async function chooseWorkspace() {
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Choose Lokate workspace folder'
    })
    if (typeof selected === 'string') {
      await openWorkspace(selected)
    }
  }

  async function loadRows() {
    if (!workspace || !selectedTable) return
    rows = await invoke('list_rows', {
      path: workspace,
      table: selectedTable,
      targetLanguage: selectedLanguage
    })
    selectedRow = null
    draftKey = ''
    draftId = ''
    preview = null
    rowRefs = null
  }

  async function chooseRow(row) {
    selectedRow = await invoke('get_row', { path: workspace, table: selectedTable, key: row.key })
    draftKey = selectedRow.key
    draftId = selectedRow.id || ''
    draftValue = selectedRow.values?.[selectedLanguage] || selectedRow.format || ''
    const workflowLanguage = selectedLanguage || sourceLanguage
    const workflow = await invoke('get_workflow', {
      path: workspace,
      table: selectedTable,
      key: row.key,
      language: workflowLanguage
    })
    status = workflow.status
    comment = workflow.comment
    context = workflow.context
    await refreshPreview()
    await refreshRowRefs()
  }

  async function refreshPreview() {
    if (!selectedRow) return
    preview = await invoke('preview_row', {
      path: workspace,
      table: selectedTable,
      key: selectedRow.key,
      language: selectedLanguage || sourceLanguage,
      draft: draftValue
    })
  }

  async function refreshRowRefs() {
    if (!selectedRow) return
    rowRefs = await invoke('key_refs', {
      path: workspace,
      table: selectedTable,
      key: selectedRow.key
    })
  }

  async function analyzeRefs() {
    await run(async () => {
      refs = await invoke('analyze_refs', { path: workspace })
      tab = 'references'
      log = `References ${refs.edges.length}, broken ${refs.broken.length}, unused ${refs.unused.length}`
    })
  }

  async function validate() {
    await run(async () => {
      const report = await invoke('validate_workspace', { path: workspace })
      state.validation = report
      tab = 'issues'
      log = `Validation: ${report.diagnostics.length} issue(s)`
    })
  }

  async function generate() {
    await run(async () => {
      const result = await invoke('generate_workspace', { path: workspace })
      log = `Generated ${result.generated_files.length} file(s).`
    })
  }

  async function saveWorkflow() {
    if (!selectedRow) return
    await invoke('set_workflow', {
      path: workspace,
      workflow: {
        table: selectedTable,
        key: selectedRow.key,
        language: selectedLanguage || sourceLanguage,
        status,
        comment,
        context,
        screenshot: '',
        updated_at: ''
      }
    })
    log = `Saved workflow for ${selectedRow.key}`
  }

  async function saveTranslation() {
    if (!selectedRow) return
    await run(async () => {
      const rowKey = selectedRow.key
      const backup = isFormatTable
        ? await invoke('update_format_row', {
            path: workspace,
            table: selectedTable,
            key: rowKey,
            newKey: draftKey,
            value: draftValue
          })
        : await invoke('update_translator_cell', {
            path: workspace,
            table: selectedTable,
            key: rowKey,
            newKey: draftKey,
            id: draftId,
            language: selectedLanguage,
            value: draftValue
          })
      await loadRows()
      await chooseRow({ key: draftKey })
      log = `Saved ${draftKey}. Backup: ${backup}`
    })
  }

  async function exportLanguagePackage() {
    if (!activeTable?.is_translator || !selectedLanguage) {
      log = 'Choose a translator table and language first.'
      return
    }
    const selected = await open({
      directory: true,
      multiple: false,
      title: `Choose export folder for ${selectedLanguage}`
    })
    if (typeof selected !== 'string') return
    await run(async () => {
      const result = await invoke('export_translator_package', {
        path: workspace,
        table: selectedTable,
        language: selectedLanguage,
        outDir: selected
      })
      packagePath = result.package_dir
      log = `Exported ${result.rows} row(s) for ${selectedLanguage}`
    })
  }

  async function importLanguagePackage() {
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Choose translator package folder'
    })
    if (typeof selected !== 'string') return
    await run(async () => {
      const result = await invoke('import_translator_package', {
        path: workspace,
        packageDir: selected
      })
      packagePath = selected
      await loadRows()
      log = `Imported ${result.updated_rows} row(s) for ${result.preview.target_language}`
    })
  }

  async function mergeAllPackages() {
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Choose folder containing translator packages'
    })
    if (typeof selected !== 'string') return
    await run(async () => {
      const result = await invoke('merge_translator_packages', {
        path: workspace,
        packagesDir: selected
      })
      await loadRows()
      log = `Merged ${result.imported.length} package(s). Skipped ${result.skipped.length}.`
    })
  }

  function tokenChips(value) {
    if (!value) return []
    return value.match(/(\[:.*?:\]|\[j(?:son)?\.[^\]]+\]|\{[^}]+\}|<style(?:\.[^>]+)?>|<\/style>)/g) || []
  }

  function syntaxParts(value) {
    if (!value) return [{ type: 'text', value: '-' }]
    const pattern = /(\[:.*?:\]|\[json\.[^\]]+\]|\[j\.[^\]]+\]|\{[^}#]+#[^}]+\}|\{[^}]+\}|<style(?:\.[^>]+)?>|<\/style>)/g
    const parts = []
    let last = 0
    for (const match of value.matchAll(pattern)) {
      if (match.index > last) parts.push({ type: 'text', value: value.slice(last, match.index) })
      const token = match[0]
      let type = 'placeholder'
      if (token.startsWith('[:')) type = 'format'
      else if (token.startsWith('[json.') || token.startsWith('[j.')) type = 'json'
      else if (token.includes('#')) type = 'ref'
      else if (token.startsWith('<')) type = 'style'
      parts.push({ type, value: token })
      last = match.index + token.length
    }
    if (last < value.length) parts.push({ type: 'text', value: value.slice(last) })
    return parts
  }

  function formatSamples(value) {
    const expressions = (value || '').match(/\[:.*?:\]/g) || []
    const placeholders = (value || '').match(/\{[^}#]+\}/g) || []
    return [...expressions, ...placeholders]
  }

  function edgeLabel(edge) {
    if (!edge) return ''
    if (edge.to?.type === 'csv') return `${edge.to.table}#${edge.to.key}`
    if (edge.to?.type === 'json') return `${edge.to.file}.${edge.to.path?.join('.')}`
    if (edge.to?.type === 'style') return `${edge.to.theme}.${edge.to.style}`
    if (edge.to?.type === 'format') return edge.to.format
    if (edge.to?.type === 'placeholder') return edge.to.name
    return edge.raw_text
  }

  function tableCategory(table) {
    if (table.is_format && table.output) return 'Final generators'
    if (table.is_format) return 'Format sources'
    if (table.is_translator && table.output) return 'Final translator files'
    if (table.stylize) return 'Styled reference dictionaries'
    if (table.is_translator) return 'Translator reference tables'
    return 'Other tables'
  }

  function tableDepth(table) {
    const source = table.key || table.path || ''
    const parts = source.split(/[/.]/).filter(Boolean)
    return Math.max(0, Math.min(5, parts.length - 1))
  }

  function groupTablesByCategory(items) {
    const order = [
      'Final translator files',
      'Final generators',
      'Translator reference tables',
      'Styled reference dictionaries',
      'Format sources',
      'Other tables'
    ]
    const groups = order.map((category) => ({ category, tables: [] }))
    for (const table of items) {
      const category = tableCategory(table)
      const group = groups.find((item) => item.category === category) || groups[groups.length - 1]
      group.tables.push(table)
    }
    for (const group of groups) {
      group.tables.sort((a, b) => a.key.localeCompare(b.key))
    }
    return groups.filter((group) => group.tables.length)
  }

  function edgeFromId(edge) {
    return `${edge.from?.table}#${edge.from?.key}`
  }

  function edgeTargetId(edge) {
    if (edge.to?.type === 'csv') return `${edge.to.table}#${edge.to.key}`
    return null
  }

  function recursiveLevels(edges, root, direction) {
    if (!edges?.length || !root) return []
    const levels = []
    const seenNodes = new Set([root])
    let frontier = [root]
    for (let depth = 0; depth < 8 && frontier.length; depth += 1) {
      const level = []
      const next = []
      for (const node of frontier) {
        for (const edge of edges) {
          const from = edgeFromId(edge)
          const to = edgeTargetId(edge)
          const matches = direction === 'outgoing' ? from === node : to === node
          if (!matches) continue
          const nextNode = direction === 'outgoing' ? to : from
          level.push({ edge, from, to, nextNode })
          if (nextNode && !seenNodes.has(nextNode)) {
            seenNodes.add(nextNode)
            next.push(nextNode)
          }
        }
      }
      if (level.length) levels.push(level)
      frontier = next
    }
    return levels
  }

  function recursiveTitle(direction, item) {
    return direction === 'outgoing'
      ? `${item.from} -> ${item.to || edgeLabel(item.edge)}`
      : `${item.from} -> ${item.to}`
  }

  function toggleCategory(category) {
    collapsedCategories = {
      ...collapsedCategories,
      [category]: !collapsedCategories[category]
    }
  }

  function resizePane(side, event) {
    event.preventDefault()
    const startX = event.clientX
    const startLeft = leftWidth
    const startRight = rightWidth

    function move(moveEvent) {
      const delta = moveEvent.clientX - startX
      if (side === 'left') {
        leftWidth = Math.min(520, Math.max(220, startLeft + delta))
      } else {
        rightWidth = Math.min(640, Math.max(320, startRight - delta))
      }
    }

    function stop() {
      window.removeEventListener('pointermove', move)
      window.removeEventListener('pointerup', stop)
    }

    window.addEventListener('pointermove', move)
    window.addEventListener('pointerup', stop)
  }

  function groupIssues(issues) {
    const groups = [
      { key: 'error', title: 'Errors', items: [] },
      { key: 'warning', title: 'Warnings', items: [] },
      { key: 'info', title: 'Info', items: [] }
    ]
    for (const issue of issues) {
      const key = issue.severity || 'info'
      const group = groups.find((item) => item.key === key) || groups[2]
      group.items.push(issue)
    }
    return groups
  }
</script>

<main class:translator={role === 'translator'}>
  <header>
    <div class="brand">
      <span class="brand-mark">L</span>
      <strong>Lokate</strong>
    </div>
    <div class="workspace-picker">
      <input class="workspace" placeholder="/path/to/resources" bind:value={workspace} />
      <button on:click={chooseWorkspace}>Browse</button>
      <button on:click={openWorkspace}>Open</button>
    </div>
    <div class="seg">
          <button class:active={role === 'developer'} on:click={() => { role = 'developer'; selectedRow = null }}>Developer</button>
          <button class:active={role === 'translator'} on:click={() => { role = 'translator'; selectedRow = null; selectedTable = tables.find((table) => table.is_translator)?.key || selectedTable; loadRows() }}>Translator</button>
    </div>
    {#if role === 'developer'}
      <button on:click={validate} disabled={!workspace}>Validate</button>
      <button on:click={analyzeRefs} disabled={!workspace}>Refs</button>
      <button on:click={importLanguagePackage} disabled={!workspace}>Import</button>
      <button on:click={mergeAllPackages} disabled={!workspace}>Merge all</button>
      <button class="primary" on:click={generate} disabled={!workspace}>Generate</button>
    {:else}
      <button class="primary" on:click={exportLanguagePackage} disabled={!workspace || !activeTable?.is_translator}>Export my language</button>
    {/if}
    {#if busy}<span class="chip">working</span>{/if}
    <button class="theme-toggle" on:click={toggleTheme} aria-label="Toggle theme">
      {theme === 'dark' ? 'Light' : 'Dark'}
    </button>
  </header>

  <nav>
    <button class:active={tab === 'editor'} on:click={() => (tab = 'editor')}>Editor</button>
    <button class:active={tab === 'references'} on:click={analyzeRefs}>References</button>
    <button class:active={tab === 'issues'} on:click={() => (tab = 'issues')}>Issues</button>
    <button class:active={tab === 'settings'} on:click={() => (tab = 'settings')}>Settings</button>
  </nav>

  {#if tab === 'editor'}
    <section class="layout" style={layoutStyle}>
      <aside>
        <div class="pane-title">
          <span>Tables</span>
          <em>{visibleTables.length}</em>
        </div>
        <div class="table-search">
          <input placeholder="Search tables, source, output" bind:value={tableQuery} />
        </div>
        {#each tableCategories as group}
          <button class="category-title" on:click={() => toggleCategory(group.category)}>
            <span>
              <b>{collapsedCategories[group.category] ? '›' : '⌄'}</b>
              {group.category}
            </span>
            <em>{group.tables.length}</em>
          </button>
          {#if !collapsedCategories[group.category]}
            <div class="category-items">
              {#each group.tables as table}
                <button class="table" style={`--level: ${tableDepth(table)}`} class:active={table.key === selectedTable} on:click={() => { selectedTable = table.key; selectedLanguage = table.languages?.[1] || table.languages?.[0] || ''; loadRows() }}>
                  <span class="tree-line"></span>
                  <span class="table-main">
                    <strong>{table.key}</strong>
                    <small>{table.path || 'no source file'}</small>
                    {#if table.output}<small class="output">final: {table.output}</small>{/if}
                  </span>
                  <span class="table-meta">
                    <b>{table.rows}</b>
                  </span>
                </button>
              {/each}
            </div>
          {/if}
        {/each}
      </aside>

      <button class="splitter" aria-label="Resize table pane" on:pointerdown={(event) => resizePane('left', event)}></button>

      <section class="grid-pane">
        <div class="toolbar">
          <input placeholder="Search rows" bind:value={query} />
          <select bind:value={selectedLanguage} on:change={loadRows}>
            {#each languages as language}
              <option value={language}>{language}</option>
            {/each}
          </select>
          <span class="count">{filteredRows.length}/{rows.length}</span>
        </div>
        <div class="grid">
          {#each filteredRows as row}
            <button class="row" class:active={selectedRow?.key === row.key} on:click={() => chooseRow(row)}>
              <code>{row.key}</code>
              <span class="syntax-line">
                {#each syntaxParts(row.target || row.source) as part}
                  <mark class="syntax-{part.type}">{part.value}</mark>
                {/each}
              </span>
            </button>
          {/each}
        </div>
      </section>

      <button class="splitter" aria-label="Resize inspector pane" on:pointerdown={(event) => resizePane('right', event)}></button>

      <aside class="inspector">
        <div class="pane-title">
          <span>Inspector</span>
          {#if selectedRow}<em>{isFormatTable ? 'format' : selectedLanguage}</em>{/if}
        </div>
        {#if selectedRow}
          <div class="meta">{selectedTable}#{selectedRow.key}</div>
          <div class="row-fields">
            <label>
              <span>Key</span>
              <input bind:value={draftKey} disabled={!canEditStructure} />
            </label>
            {#if !isFormatTable}
              <label>
                <span>Id</span>
                <input bind:value={draftId} disabled={!canEditStructure} />
              </label>
            {/if}
          </div>
          <div class="table-info">
            <span>{activeTable?.is_translator ? 'Translator file' : 'Format file'}</span>
            <code>{activeTable?.path || '-'}</code>
            {#if activeTable?.output}
              <span>Final output</span>
              <code>{activeTable.output}</code>
            {/if}
          </div>
          <div class="field-label">Source</div>
          <div class="source syntax-block">
            {#each syntaxParts(selectedRow.values?.[sourceLanguage] || selectedRow.format) as part}
              <mark class="syntax-{part.type}">{part.value}</mark>
            {/each}
          </div>

          <div class="mode">
            <button class:active={rawMode} on:click={() => (rawMode = true)}>Raw</button>
            <button class:active={!rawMode} on:click={() => (rawMode = false)}>Chips</button>
          </div>
          {#if rawMode}
            <textarea bind:value={draftValue} on:input={refreshPreview} spellcheck="false" disabled={!canEditText}></textarea>
            <div class="syntax-block editor-highlight">
              {#each syntaxParts(draftValue) as part}
                <mark class="syntax-{part.type}">{part.value}</mark>
              {/each}
            </div>
          {:else}
            <div class="chip-editor">
              {#each tokenChips(draftValue) as token}
                <button class="token">{token}</button>
              {/each}
              <textarea bind:value={draftValue} on:input={refreshPreview} spellcheck="false" disabled={!canEditText}></textarea>
            </div>
          {/if}

          <div class="field-label">Rendered</div>
          <div class="rendered syntax-block">
            {#each syntaxParts(preview?.output_value || '-') as part}
              <mark class="syntax-{part.type}">{part.value}</mark>
            {/each}
          </div>

          {#if isFormatTable || formatSamples(draftValue).length}
            <div class="field-label">Format details</div>
            <div class="format-panel">
              <div>
                <span>Sample args</span>
                <code>{formatSamples(draftValue).length ? formatSamples(draftValue).join('  ') : 'No inline format expression in this row'}</code>
              </div>
              <div>
                <span>Outgoing references</span>
                <code>{rowRefs?.outgoing?.length || 0}</code>
              </div>
            </div>
          {/if}

          <div class="field-label">Validation</div>
          {#if preview?.diagnostics?.length}
            {#each preview.diagnostics as issue}
              <div class="issue error">{issue.message}</div>
            {/each}
          {:else}
            <div class="issue ok">No structural issues.</div>
          {/if}

          <div class="field-label">References</div>
          <div class="ref-cards">
            <span>In {rowRefs?.incoming?.length || 0}</span>
            <span>Out {rowRefs?.outgoing?.length || 0}</span>
            <span>Impact {rowRefs?.transitive_incoming?.length || 0}</span>
            <span>Deps {rowRefs?.transitive_outgoing?.length || 0}</span>
          </div>
          {#if rowRefs?.outgoing?.length}
            <div class="ref-list">
              {#each rowRefs.outgoing.slice(0, 8) as edge}
                <div>
                  <b>{edge.kind}</b>
                  <code>{edgeLabel(edge)}</code>
                  <small>{edge.status}</small>
                </div>
              {/each}
            </div>
          {/if}

          <div class="field-label">Recursive references</div>
          <div class="recursive-graph">
            <div class="recursive-column">
              <strong>Dependencies</strong>
              {#if recursiveLevels(rowRefs?.transitive_outgoing, `${selectedTable}#${selectedRow.key}`, 'outgoing').length}
                {#each recursiveLevels(rowRefs?.transitive_outgoing, `${selectedTable}#${selectedRow.key}`, 'outgoing') as level, depth}
                  <div class="recursive-level">
                    <span class="depth">L{depth + 1}</span>
                    {#each level as item}
                      <div class="recursive-edge" title={recursiveTitle('outgoing', item)}>
                        <code>{item.from}</code>
                        <span>-></span>
                        <code>{item.to || edgeLabel(item.edge)}</code>
                      </div>
                    {/each}
                  </div>
                {/each}
              {:else}
                <p>No recursive dependencies.</p>
              {/if}
            </div>
            <div class="recursive-column">
              <strong>Impact</strong>
              {#if recursiveLevels(rowRefs?.transitive_incoming, `${selectedTable}#${selectedRow.key}`, 'incoming').length}
                {#each recursiveLevels(rowRefs?.transitive_incoming, `${selectedTable}#${selectedRow.key}`, 'incoming') as level, depth}
                  <div class="recursive-level">
                    <span class="depth">L{depth + 1}</span>
                    {#each level as item}
                      <div class="recursive-edge" title={recursiveTitle('incoming', item)}>
                        <code>{item.from}</code>
                        <span>-></span>
                        <code>{item.to}</code>
                      </div>
                    {/each}
                  </div>
                {/each}
              {:else}
                <p>No recursive impact.</p>
              {/if}
            </div>
          </div>

          <div class="field-label">Status</div>
          <select bind:value={status}>
            <option>Todo</option>
            <option>In Progress</option>
            <option>Done</option>
            <option>Needs Context</option>
            <option>Blocked</option>
          </select>
          <div class="field-label">Comment</div>
          <textarea bind:value={comment}></textarea>
          <div class="field-label">Context</div>
          <textarea bind:value={context}></textarea>
          <div class="actions">
            <button class="primary" on:click={saveTranslation}>Save translation</button>
            <button on:click={saveWorkflow}>Save status/comments</button>
          </div>
        {:else}
          <div class="empty-state">
            <strong>No row selected</strong>
            <p>Select a row to edit translations, preview compiled output, and inspect references.</p>
          </div>
        {/if}
      </aside>
    </section>
  {:else if tab === 'references'}
    <section class="panel">
      <div class="panel-header">
        <div>
          <h2>Reference Dashboard</h2>
          <p>Workspace-level reference health, broken links, unused keys, and cycles.</p>
        </div>
        <button class="primary" on:click={analyzeRefs} disabled={!workspace}>Refresh</button>
      </div>
      <div class="dashboard-cards">
        <div><strong>{referenceStats.edges}</strong><span>Total references</span></div>
        <div><strong>{referenceStats.broken}</strong><span>Broken</span></div>
        <div><strong>{referenceStats.unused}</strong><span>Unused keys</span></div>
        <div><strong>{referenceStats.cycles}</strong><span>Cycles</span></div>
      </div>
      {#if refs}
        <div class="dashboard-grid">
          <section>
            <h3>Broken references</h3>
            {#each refs.broken.slice(0, 80) as edge}
              <div class="dashboard-row bad">
                <code>{edge.from.table}#{edge.from.key}</code>
                <span>{edge.raw_text}</span>
                <em>{edge.status}</em>
              </div>
            {:else}
              <div class="empty-row">No broken references.</div>
            {/each}
          </section>
          <section>
            <h3>Unused keys</h3>
            {#each refs.unused.slice(0, 120) as item}
              <div class="dashboard-row">
                <code>{item.table}#{item.key}</code>
              </div>
            {:else}
              <div class="empty-row">No unused keys.</div>
            {/each}
          </section>
          <section class="wide">
            <h3>Cycles</h3>
            {#each refs.cycles.slice(0, 40) as cycle}
              <div class="dashboard-row warn">
                <code>{cycle.join(' -> ')}</code>
              </div>
            {:else}
              <div class="empty-row">No recursive cycles detected.</div>
            {/each}
          </section>
        </div>
      {:else}
        <div class="empty-state">
          <strong>No reference report yet</strong>
          <p>Run reference analysis to inspect workspace dependencies.</p>
        </div>
      {/if}
    </section>
  {:else if tab === 'issues'}
    <section class="panel">
      <div class="panel-header">
        <div>
          <h2>Issues</h2>
          <p>Validation issues grouped by severity with table, key, language, and file context.</p>
        </div>
        <button class="primary" on:click={validate} disabled={!workspace}>Validate</button>
      </div>
      <div class="dashboard-cards">
        {#each issueGroups as group}
          <div>
            <strong>{group.items.length}</strong>
            <span>{group.title}</span>
          </div>
        {/each}
      </div>
      <div class="issue-sections">
        {#each issueGroups as group}
          <section>
            <h3>{group.title}</h3>
            {#each group.items.slice(0, 200) as issue}
              <div class="issue-row {issue.severity}">
                <div>
                  <strong>{issue.code}</strong>
                  <span>{issue.message}</span>
                </div>
                <code>{issue.table || issue.file || 'workspace'}{issue.key ? `#${issue.key}` : ''}{issue.language ? ` · ${issue.language}` : ''}</code>
              </div>
            {:else}
              <div class="empty-row">No {group.title.toLowerCase()}.</div>
            {/each}
          </section>
        {/each}
      </div>
    </section>
  {:else}
    <section class="panel">
      <h2>Settings</h2>
      <p>Canonical syntax is preserved in CSV files. Chips are an editing layer only.</p>
    </section>
  {/if}

  <footer>{log}</footer>
</main>
