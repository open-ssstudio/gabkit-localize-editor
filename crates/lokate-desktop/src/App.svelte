<script>
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { open } from '@tauri-apps/plugin-dialog'

  const storedTheme = typeof localStorage !== 'undefined' ? localStorage.getItem('lokate-theme') : null
  let workspace = ''
  let theme = storedTheme === 'dark' ? 'dark' : 'light'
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
  let busy = false
  let collapsedCategories = {}
  let formatSampleValues = {}
  let creatingKey = false
  let composerMode = 'create'
  let composerArg = ''
  let composerParent = null
  let newKey = ''
  let newId = ''
  let newValue = ''
  let newSourceRef = ''
  let newSourceTable = ''
  let newSourceKey = ''
  let newSourceValue = ''
  let newSourceRows = []
  let loadedSourceTable = ''
  let newArgValues = {}
  let composerRenderedText = '-'
  let composerRenderToken = 0
  let completionItems = []
  let sourceRefOpen = false
  let sourceRefIndex = 0
  let editorScrollTop = 0
  let editorScrollLeft = 0
  let contextMenu = null
  let leftWidth = 300
  let rightWidth = 430

  $: rowSearchItems = rows.map((row) => ({
    item: row,
    search: `${row.key} ${row.id || ''} ${row.source || ''} ${row.target || ''}`.toLowerCase()
  }))
  $: completionSearchItems = completionItems.map((item) => ({
    item,
    search: `${item.kind} ${item.label} ${item.value}`.toLowerCase()
  }))
  $: tableSearchItems = tables
    .filter((table) => tableVisibleInTab(table, tab))
    .map((table) => ({
      item: table,
      search: `${table.key} ${table.path || ''} ${table.output || ''}`.toLowerCase()
    }))
  $: visibleTables = fuzzyFilter(tableSearchItems, tableQuery, 600)
  $: tableCategories = groupTablesByCategory(visibleTables)
  $: activeTable = tables.find((table) => table.key === selectedTable)
  $: languages = activeTable?.languages || state?.languages || []
  $: sourceLanguage = state?.source_language || languages[0] || ''
  $: canEditStructure = role === 'developer'
  $: canEditText = role === 'developer' || activeTable?.is_translator
  $: isFormatTable = activeTable?.is_format
  $: editableValue = isFormatTable ? selectedRow?.format || '' : selectedRow?.values?.[selectedLanguage] || ''
  $: filteredRows = fuzzyFilter(rowSearchItems, query, 400)
  $: layoutStyle = `grid-template-columns: ${leftWidth}px 6px minmax(380px, 1fr) 6px ${rightWidth}px`
  $: issueGroups = groupIssues(state?.validation?.diagnostics || [])
  $: referenceStats = {
    edges: refs?.edges?.length || 0,
    broken: refs?.broken?.length || 0,
    unused: refs?.unused?.length || 0,
    cycles: refs?.cycles?.length || 0
  }
  $: formatTemplate = preview?.output_value || draftValue || ''
  $: formatArgNames = formatArgumentNames(formatTemplate)
  $: syncFormatSampleValues(formatArgNames)
  $: sampledFormatValue = applyFormatSamples(formatTemplate, formatSampleValues)
  $: sampledFormatParts = productionTextParts(sampledFormatValue)
  $: renderedParts = productionTextParts(preview?.output_value || '-')
  $: allStyles = flattenStyles(state?.styles)
  $: sourceTables = tables.filter((table) => table.is_translator)
  $: formatTables = tables.filter((table) => table.is_format)
  $: filteredSourceRefs = filterSourceRefs(completionItems, newSourceRef)
  $: sourceRefOptions = [
    { kind: 'source-string', label: 'Source string', value: 'Use the text area below' },
    ...filteredSourceRefs
  ]
  $: clampSourceRefIndex(sourceRefOptions.length)
  $: selectedSourceRow = newSourceTable && newSourceKey ? newSourceRows.find((row) => row.key === newSourceKey.trim()) : null
  $: selectedSourceValue = newSourceValue || selectedSourceRow?.source || selectedSourceRow?.target || ''
  $: newArgTemplate = selectedSourceValue || newValue
  $: newArgNames = formatArgumentNames(newArgTemplate)
  $: syncNewArgValues(newArgNames)
  $: newBuiltFormat = buildNewFormatValue()
  $: composerPreviewValue = valueToCreate()
  $: refreshComposerPreview(composerPreviewValue, selectedTable, selectedLanguage || sourceLanguage, workspace, creatingKey)
  $: newPreviewParts = productionTextParts(composerRenderedText || '-')
  $: newIssueReport = buildNewIssueReport()
  $: rowStyleUsages = collectStyleUsages(
    [selectedRow?.values?.[sourceLanguage], draftValue, preview?.output_value].filter(Boolean).join('\n')
  )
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
      const firstTable = selectableTablesForTab(tab).find(Boolean) || selectableTablesForTab('editor')[0] || tables[0]
      selectedTable = firstTable?.key || ''
      selectedLanguage = firstTable?.languages?.[1] || firstTable?.languages?.[0] || state.source_language || ''
      await loadRows()
      await loadCompletionItems()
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
    creatingKey = false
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

  function tableVisibleInTab(table, nextTab = tab) {
    if (nextTab === 'formats') return role === 'developer' && table.is_format
    if (nextTab === 'editor') return !table.is_format && (role === 'developer' || table.is_translator)
    return role === 'developer' || table.is_translator
  }

  function selectableTablesForTab(nextTab) {
    return tables.filter((table) => tableVisibleInTab(table, nextTab))
  }

  async function switchTab(nextTab) {
    tab = nextTab
    if (nextTab !== 'editor' && nextTab !== 'formats') return
    const visible = selectableTablesForTab(nextTab)
    if (!visible.some((table) => table.key === selectedTable)) {
      const first = visible[0]
      selectedTable = first?.key || ''
      selectedLanguage = first?.languages?.[1] || first?.languages?.[0] || state?.source_language || ''
      selectedRow = null
      rows = []
      if (selectedTable) await loadRows()
    }
  }

  async function chooseTable(table) {
    selectedTable = table.key
    selectedLanguage = table.languages?.[1] || table.languages?.[0] || ''
    await loadRows()
  }

  function openRowContextMenu(event, row) {
    event.preventDefault()
    event.stopPropagation()
    contextMenu = { type: 'row', x: event.clientX, y: event.clientY, row }
  }

  function openTableContextMenu(event, table) {
    event.preventDefault()
    event.stopPropagation()
    contextMenu = { type: 'table', x: event.clientX, y: event.clientY, table }
  }

  function closeContextMenu() {
    contextMenu = null
  }

  function handleContextMenuKeydown(event) {
    if (event.key === 'Escape') closeContextMenu()
  }

  function uniqueDuplicateKey(baseKey) {
    const existing = new Set(rows.map((row) => row.key))
    let candidate = `${baseKey}_copy`
    let index = 2
    while (existing.has(candidate)) {
      candidate = `${baseKey}_copy_${index}`
      index += 1
    }
    return candidate
  }

  async function duplicateRowFromMenu(row = contextMenu?.row) {
    if (!row || !workspace || !selectedTable) return
    const newKey = window.prompt('Duplicate key as', uniqueDuplicateKey(row.key))
    closeContextMenu()
    if (!newKey?.trim()) return
    await run(async () => {
      const backup = await invoke('duplicate_row', {
        path: workspace,
        table: selectedTable,
        key: row.key,
        newKey: newKey.trim()
      })
      await loadRows()
      await chooseRow({ key: newKey.trim() })
      log = `Duplicated ${row.key} to ${newKey.trim()}. Backup: ${backup}`
    })
  }

  async function openTableSourceFromMenu(table = contextMenu?.table) {
    closeContextMenu()
    if (!workspace || !table?.path) return
    await run(async () => {
      await invoke('open_source_in_explorer', {
        path: workspace,
        filePath: table.path
      })
      log = `Opened ${table.path} in file explorer.`
    })
  }

  async function editRowFromMenu(row = contextMenu?.row) {
    closeContextMenu()
    if (!row) return
    await editRowFromGrid(row)
  }

  async function deleteRowFromMenu(row = contextMenu?.row) {
    closeContextMenu()
    if (!row) return
    await chooseRow(row)
    await deleteSelectedRow()
  }

  async function editRowFromGrid(row) {
    await chooseRow(row)
    await startEditRow()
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
    return syntaxPartsInRange(value, 0, value.length, 0)
  }

  function syntaxPartsInRange(value, start, end, depth) {
    const parts = []
    let index = start
    while (index < end) {
      const formatEnd = value.startsWith('[:', index) ? findFormatEnd(value, index, end) : -1
      if (formatEnd > -1) {
        parts.push({ type: syntaxClass('format', depth), value: '[:' })
        parts.push(...syntaxPartsInRange(value, index + 2, formatEnd, depth + 1))
        parts.push({ type: syntaxClass('format', depth), value: ':]' })
        index = formatEnd + 2
        continue
      }

      const bracketEnd = value[index] === '[' ? value.indexOf(']', index + 1) : -1
      if (bracketEnd > -1 && bracketEnd < end) {
        const token = value.slice(index, bracketEnd + 1)
        const body = token.slice(1, -1)
        if (body.startsWith('json.') || body.startsWith('j.')) {
          parts.push({ type: syntaxClass('json', depth), value: token })
          index = bracketEnd + 1
          continue
        }
        if (body.includes('#')) {
          parts.push({ type: syntaxClass('ref', depth), value: token })
          index = bracketEnd + 1
          continue
        }
      }

      const braceEnd = value[index] === '{' ? value.indexOf('}', index + 1) : -1
      if (braceEnd > -1 && braceEnd < end) {
        const token = value.slice(index, braceEnd + 1)
        parts.push({ type: syntaxClass(token.includes('#') ? 'ref' : 'placeholder', depth), value: token })
        index = braceEnd + 1
        continue
      }

      const tagMatch = value.slice(index, end).match(/^<\/?(?:stype|style|color|b|i|size)(?:[.=][^>]+)?>/)
      if (tagMatch) {
        parts.push({ type: syntaxClass('style', depth), value: tagMatch[0] })
        index += tagMatch[0].length
        continue
      }

      if (value.startsWith('::', index)) {
        parts.push({ type: syntaxClass('format', Math.max(0, depth - 1)), value: '::' })
        index += 2
        continue
      }

      const next = nextSyntaxIndex(value, index + 1, end)
      parts.push({ type: 'text', value: value.slice(index, next) })
      index = next
    }
    return parts
  }

  function syntaxClass(type, depth) {
    return `${type} syntax-depth-${Math.min(depth, 5)}`
  }

  function nextSyntaxIndex(value, start, end) {
    const indexes = ['[:', '[', '{', '<', '::']
      .map((token) => value.indexOf(token, start))
      .filter((index) => index > -1 && index < end)
    return indexes.length ? Math.min(...indexes) : end
  }

  function findFormatEnd(value, start, end) {
    let depth = 0
    for (let index = start; index < end; index += 1) {
      if (value.startsWith('[:', index)) {
        depth += 1
        index += 1
      } else if (value.startsWith(':]', index)) {
        depth -= 1
        if (depth === 0) return index
        index += 1
      }
    }
    return -1
  }

  function formatSamples(value) {
    return formatArgumentNames(value).map((name) => `{${name}}`)
  }

  function startCreateKey() {
    creatingKey = true
    composerMode = 'create'
    composerArg = ''
    selectedRow = null
    preview = null
    rowRefs = null
    resetComposer('', '', '')
  }

  async function startEditArg(arg) {
    composerParent = snapshotComposer()
    creatingKey = true
    composerMode = 'arg'
    composerArg = arg
    await resetComposer('', '', newArgValues[arg] || '')
  }

  async function startEditRow() {
    if (!selectedRow) return
    creatingKey = true
    composerMode = 'row'
    composerArg = ''
    await resetComposer('', draftId, draftValue)
  }

  async function resetComposer(key = '', id = '', value = '') {
    newKey = key
    newId = id
    newValue = ''
    newSourceRef = ''
    newSourceTable = ''
    newSourceKey = ''
    newSourceValue = ''
    newSourceRows = []
    loadedSourceTable = ''
    newArgValues = {}
    composerRenderedText = value || '-'
    const parsed = parseFormatCall(value)
    if (parsed) {
      await updateSourceRef(`${parsed.table}#${parsed.key}`)
      const sourceRow = newSourceRows.find((row) => row.key === parsed.key)
      const names = formatArgumentNames(newSourceValue || sourceRow?.source || sourceRow?.target || '')
      const next = {}
      parsed.args.forEach((argValue, index) => {
        next[names[index] || String(index)] = argValue
      })
      newArgValues = next
    } else if (parseSingleCsvReference(value)) {
      const ref = parseSingleCsvReference(value)
      await updateSourceRef(`${ref.table}#${ref.key}`)
    } else {
      newValue = value
    }
  }

  async function loadNewSourceRows() {
    if (!workspace || !newSourceTable) return
    newSourceRows = await invoke('list_rows', {
      path: workspace,
      table: newSourceTable,
      targetLanguage: selectedLanguage || sourceLanguage
    })
    loadedSourceTable = newSourceTable
  }

  async function loadCompletionItems() {
    if (!workspace) return
    completionItems = await invoke('completion_items', {
      path: workspace,
      query: ''
    })
  }

  async function refreshComposerPreview(value, table, language, path, open) {
    const token = ++composerRenderToken
    if (!open) return
    if (!path || !table || !value) {
      composerRenderedText = value || '-'
      return
    }
    try {
      const rendered = await invoke('resolve_preview', {
        path,
        table,
        language,
        value
      })
      if (token === composerRenderToken) composerRenderedText = rendered || value || '-'
    } catch (_error) {
      if (token === composerRenderToken) composerRenderedText = renderComposerText() || value || '-'
    }
  }

  async function createKey() {
    const value = valueToCreate()
    if (composerMode === 'arg') {
      const parent = composerParent
      const argName = composerArg
      if (parent) {
        restoreComposer(parent)
        newArgValues = { ...newArgValues, [argName]: value }
        composerParent = null
      } else {
        updateNewArg(argName, value)
        closeComposer()
      }
      return
    }
    if (composerMode === 'row') {
      draftValue = value
      closeComposer()
      await saveTranslation()
      return
    }
    if (!newKey.trim()) {
      log = 'New key cannot be empty.'
      return
    }
    if (!value.trim()) {
      log = 'New value cannot be empty.'
      return
    }
    await run(async () => {
      const backup = isFormatTable
        ? await invoke('create_format_row', {
            path: workspace,
            table: selectedTable,
            key: newKey,
            value
          })
        : await invoke('create_translator_row', {
            path: workspace,
            table: selectedTable,
            key: newKey,
            id: newId,
            language: selectedLanguage || sourceLanguage,
            value
          })
      creatingKey = false
      await loadRows()
      await chooseRow({ key: newKey })
      log = `Created ${newKey}. Backup: ${backup}`
    })
  }

  async function deleteSelectedRow() {
    if (!selectedRow || !canEditStructure) return
    const rowKey = selectedRow.key
    const ok = window.confirm(`Delete ${selectedTable}#${rowKey}?`)
    if (!ok) return
    await run(async () => {
      const backup = await invoke('delete_row', {
        path: workspace,
        table: selectedTable,
        key: rowKey
      })
      selectedRow = null
      draftKey = ''
      draftId = ''
      draftValue = ''
      preview = null
      rowRefs = null
      await loadRows()
      log = `Deleted ${rowKey}. Backup: ${backup}`
    })
  }

  function closeComposer() {
    if (composerMode === 'arg' && composerParent) {
      restoreComposer(composerParent)
      composerParent = null
      return
    }
    creatingKey = false
    composerMode = 'create'
    composerArg = ''
    composerParent = null
    closeFloatingPanels()
  }

  function snapshotComposer() {
    return {
      mode: composerMode,
      arg: composerArg,
      key: newKey,
      id: newId,
      value: newValue,
      sourceRef: newSourceRef,
      sourceTable: newSourceTable,
      sourceKey: newSourceKey,
      sourceValue: newSourceValue,
      sourceRows: newSourceRows,
      loadedTable: loadedSourceTable,
      argValues: { ...newArgValues }
    }
  }

  function restoreComposer(snapshot) {
    composerMode = snapshot.mode
    composerArg = snapshot.arg
    newKey = snapshot.key
    newId = snapshot.id
    newValue = snapshot.value
    newSourceRef = snapshot.sourceRef
    newSourceTable = snapshot.sourceTable
    newSourceKey = snapshot.sourceKey
    newSourceValue = snapshot.sourceValue
    newSourceRows = snapshot.sourceRows
    loadedSourceTable = snapshot.loadedTable
    newArgValues = snapshot.argValues
    closeFloatingPanels()
  }

  function formatArgumentNames(value) {
    const names = []
    for (const match of (value || '').matchAll(/\{([^}#]+)\}/g)) {
      const name = match[1].trim()
      if (name && !names.includes(name)) names.push(name)
    }
    return names
  }

  function syncFormatSampleValues(names) {
    const next = {}
    let changed = false
    for (const name of names) {
      const existing = formatSampleValues[name]
      next[name] = existing ?? defaultSampleValue(name)
      if (next[name] !== existing) changed = true
    }
    for (const key of Object.keys(formatSampleValues)) {
      if (!names.includes(key)) changed = true
    }
    if (changed) formatSampleValues = next
  }

  function defaultSampleValue(name) {
    const lower = name.toLowerCase()
    if (/^\d+$/.test(name)) return String((Number(name) + 1) * 10)
    if (lower.includes('percent')) return '25%'
    if (lower.includes('damage') || lower.includes('atk')) return '10'
    if (lower.includes('count') || lower.includes('number') || lower.includes('amount')) return '3'
    if (lower.includes('item')) return 'Sticky Web'
    return '10'
  }

  function updateFormatSample(name, value) {
    formatSampleValues = { ...formatSampleValues, [name]: value }
  }

  function applyFormatSamples(template, samples) {
    let output = template || ''
    for (const name of formatArgumentNames(output)) {
      output = output.replaceAll(`{${name}}`, samples[name] ?? '')
    }
    return output
  }

  function productionTextParts(value) {
    const parts = []
    const stack = []
    const pattern = /<(\/)?(stype|style|color|b|i|size)(?:[.=]([^>]+))?>/g
    let last = 0
    for (const match of (value || '').matchAll(pattern)) {
      if (match.index > last) {
        parts.push({ text: value.slice(last, match.index), classes: activeClasses(stack), style: activeStyle(stack) })
      }
      if (match[1]) stack.pop()
      else stack.push(styleToken(match[2], match[3] || ''))
      last = match.index + match[0].length
    }
    if (last < (value || '').length) {
      parts.push({ text: value.slice(last), classes: activeClasses(stack), style: activeStyle(stack) })
    }
    return parts.length ? parts : [{ text: '-', classes: '', style: '' }]
  }

  function activeClasses(stack) {
    return stack.map((item) => item.className).filter(Boolean).join(' ')
  }

  function activeStyle(stack) {
    return stack.map((item) => item.style).filter(Boolean).join('; ')
  }

  function styleToken(tag, value) {
    if (tag === 'b') return { className: 'rich-bold' }
    if (tag === 'i') return { className: 'rich-italic' }
    if (tag === 'size') return { className: 'rich-large' }
    if (tag === 'color') return { style: colorStyle(value), className: '' }
    const config = styleConfig('default_hightlight1', value || activeTable?.style || '')
    if (config) return { style: styleEntryCss(config), className: '' }
    return { className: styleClass(value), style: '' }
  }

  function styleClass(name) {
    const normalized = name.trim().toLowerCase()
    if (normalized.includes('red')) return 'sample-red'
    if (normalized.includes('green')) return 'sample-green'
    if (normalized.includes('blue')) return 'sample-blue'
    if (normalized.includes('yellow') || normalized.includes('gold')) return 'sample-yellow'
    if (normalized.startsWith('#')) return ''
    return 'sample-accent'
  }

  function colorStyle(value) {
    const color = (value || '').trim()
    if (/^#[0-9a-f]{3,8}$/i.test(color) || /^[a-z]+$/i.test(color) || /^rgba?\(/i.test(color)) {
      return `color: ${color}`
    }
    return ''
  }

  function styleEntryCss(config) {
    if (!config) return ''
    const rules = []
    if (config.color) rules.push(colorStyle(config.color))
    if ((config.style || '').split(',').map((item) => item.trim()).includes('bold')) rules.push('font-weight: 800')
    if ((config.style || '').split(',').map((item) => item.trim()).includes('italic')) rules.push('font-style: italic')
    if (config.size) {
      const size = String(config.size).trim()
      rules.push(`font-size: ${size.endsWith('%') ? size : `${Number(size) || 100}%`}`)
    }
    return rules.filter(Boolean).join('; ')
  }

  function styleConfig(theme, name) {
    return state?.styles?.[theme]?.[name] || null
  }

  function flattenStyles(styles) {
    const items = []
    for (const [theme, entries] of Object.entries(styles || {})) {
      for (const [name, config] of Object.entries(entries || {})) {
        items.push({
          theme,
          name,
          config,
          css: styleEntryCss(config),
          text: `${name} sample`
        })
      }
    }
    return items
  }

  function collectStyleUsages(value) {
    const usages = []
    const seen = new Set()
    const pattern = /<(\/)?(stype|style|color|b|i|size)(?:[.=]([^>]+))?>/g
    for (const match of (value || '').matchAll(pattern)) {
      if (match[1]) continue
      const tag = match[2]
      const rawValue = match[3] || ''
      const name = tag === 'style' && !rawValue ? activeTable?.style || 'default' : rawValue || tag
      const key = `${tag}:${name}`
      if (seen.has(key)) continue
      seen.add(key)
      const config = tag === 'style' || tag === 'stype' ? styleConfig('default_hightlight1', name) : null
      usages.push({
        tag,
        name,
        config,
        css: config ? styleEntryCss(config) : tag === 'color' ? colorStyle(name) : '',
        sample: tag === 'color' ? 'Color sample' : `${name} sample`
      })
    }
    if (activeTable?.style && !seen.has(`table:${activeTable.style}`)) {
      const config = styleConfig('default_hightlight1', activeTable.style)
      usages.push({
        tag: 'table default',
        name: activeTable.style,
        config,
        css: styleEntryCss(config),
        sample: `${activeTable.style} sample`
      })
    }
    return usages
  }

  function styleConfigText(config) {
    if (!config) return 'No style.json entry'
    return Object.entries(config)
      .filter(([, value]) => value !== '')
      .map(([key, value]) => `${key}: ${value}`)
      .join(', ') || 'Empty style entry'
  }

  function syncNewArgValues(names) {
    const next = { ...newArgValues }
    let changed = false
    for (const name of names) {
      if (!(name in next)) {
        next[name] = defaultSampleValue(name)
        changed = true
      }
    }
    for (const key of Object.keys(next)) {
      if (!names.includes(key)) {
        delete next[key]
        changed = true
      }
    }
    if (changed) newArgValues = next
  }

  function updateNewArg(name, value) {
    newArgValues = { ...newArgValues, [name]: value }
  }

  function closeFloatingPanels() {
    sourceRefOpen = false
  }

  function clampSourceRefIndex(length) {
    if (!length) {
      sourceRefIndex = 0
    } else if (sourceRefIndex >= length) {
      sourceRefIndex = length - 1
    } else if (sourceRefIndex < 0) {
      sourceRefIndex = 0
    }
  }

  function chooseSourceOption(option) {
    if (option?.kind === 'source-string') {
      updateSourceRef('')
      sourceRefOpen = false
      return
    }
    chooseSourceRef(option)
  }

  function handleSourceRefKeydown(event) {
    if (!sourceRefOpen && ['ArrowDown', 'ArrowUp'].includes(event.key)) {
      sourceRefOpen = true
    }
    if (!sourceRefOpen) return
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      sourceRefIndex = Math.min(sourceRefIndex + 1, sourceRefOptions.length - 1)
    } else if (event.key === 'ArrowUp') {
      event.preventDefault()
      sourceRefIndex = Math.max(sourceRefIndex - 1, 0)
    } else if (event.key === 'Enter') {
      event.preventDefault()
      chooseSourceOption(sourceRefOptions[sourceRefIndex])
    } else if (event.key === 'Escape') {
      event.preventDefault()
      sourceRefOpen = false
    }
  }

  function syncEditorScroll(event) {
    editorScrollTop = event.currentTarget.scrollTop
    editorScrollLeft = event.currentTarget.scrollLeft
  }

  function filterSourceRefs(items, queryText) {
    return fuzzyFilter(
      completionSearchItems.filter((entry) => entry.item.kind === 'reference'),
      normalizeSourceRef(queryText),
      80
    )
  }

  function fuzzyFilter(entries, queryText, limit) {
    const q = (queryText || '').trim().toLowerCase()
    if (!q) return entries.slice(0, limit).map((entry) => entry.item)
    const scored = []
    for (const entry of entries) {
      const score = fuzzyScore(entry.search, q)
      if (score >= 0) scored.push({ item: entry.item, score })
    }
    scored.sort((a, b) => a.score - b.score)
    return scored.slice(0, limit).map((entry) => entry.item)
  }

  function fuzzyScore(text, queryText) {
    const exact = text.indexOf(queryText)
    if (exact >= 0) return exact
    let position = 0
    let score = 0
    let streak = 0
    for (let index = 0; index < queryText.length; index += 1) {
      const found = text.indexOf(queryText[index], position)
      if (found < 0) return -1
      streak = found === position ? streak + 1 : 0
      score += found + (found - position) * 6 - streak * 4
      position = found + 1
    }
    return score + text.length * 0.01
  }

  async function updateSourceRef(value) {
    newSourceRef = value
    const parsed = parseSourceRef(value)
    newSourceTable = parsed.table
    newSourceKey = parsed.key
    newSourceValue = ''
    if (!parsed.table || !parsed.key) {
      newSourceRows = []
      loadedSourceTable = ''
      return
    }
    if (parsed.table !== loadedSourceTable || !newSourceRows.length) {
      await loadNewSourceRows()
    }
    const summary = newSourceRows.find((row) => row.key === parsed.key)
    newSourceValue = summary?.source || summary?.target || ''
    await loadSelectedSourceValue(parsed.table, parsed.key)
  }

  async function loadSelectedSourceValue(table, key) {
    if (!workspace || !table || !key) return
    try {
      const row = await invoke('get_row', {
        path: workspace,
        table,
        key
      })
      newSourceValue = rowValueForRender(row)
    } catch (_error) {
      newSourceValue = ''
    }
  }

  function rowValueForRender(row) {
    if (!row) return ''
    if (row.format) return row.format
    const values = row.values || {}
    const languageCandidates = [
      sourceLanguage,
      selectedLanguage,
      ...(row.languages || []),
      ...Object.keys(values)
    ].filter(Boolean)
    for (const language of languageCandidates) {
      if (values[language]) return values[language]
    }
    return ''
  }

  async function chooseSourceRef(item) {
    await updateSourceRef(item.label || normalizeSourceRef(item.value))
    sourceRefOpen = false
  }

  function normalizeSourceRef(value) {
    return (value || '').trim().replace(/^\[/, '').replace(/\]$/, '')
  }

  function parseSourceRef(value) {
    const normalized = normalizeSourceRef(value)
    const [table, ...rest] = normalized.split('#')
    return {
      table: (table || '').trim(),
      key: rest.join('#').trim()
    }
  }

  function nestedArgNames(value) {
    return formatArgumentNames(value)
  }

  function updateNestedArg(parent, child, value) {
    const current = newArgValues[parent] || ''
    const next = current.includes(`{${child}}`)
      ? current.replaceAll(`{${child}}`, value)
      : `${current}${current ? ' ' : ''}${value}`
    updateNewArg(parent, next)
  }

  function parseFormatCall(value) {
    const text = (value || '').trim()
    if (!text.startsWith('[:[') || !text.endsWith(':]')) return null
    const headEnd = text.indexOf(']')
    if (headEnd < 0) return null
    const head = text.slice(3, headEnd)
    const [table, ...keyParts] = head.split('#')
    const key = keyParts.join('#').trim()
    if (!table.trim() || !key) return null
    const rest = text.slice(headEnd + 1, -2)
    if (rest && !rest.startsWith('::')) return null
    return {
      table: table.trim(),
      key,
      args: rest ? splitFormatArgs(rest.slice(2)) : []
    }
  }

  function splitFormatArgs(value) {
    if (!value) return []
    const args = []
    let start = 0
    let nestedDepth = 0
    let squareDepth = 0
    for (let index = 0; index < value.length; index += 1) {
      if (value.startsWith('[:', index)) {
        nestedDepth += 1
        index += 1
        continue
      }
      if (value.startsWith(':]', index) && nestedDepth > 0) {
        nestedDepth -= 1
        index += 1
        continue
      }
      const char = value[index]
      if (char === '[') squareDepth += 1
      else if (char === ']' && squareDepth > 0) squareDepth -= 1
      if (nestedDepth === 0 && squareDepth === 0 && value.startsWith('::', index)) {
        args.push(value.slice(start, index))
        start = index + 2
        index += 1
      }
    }
    args.push(value.slice(start))
    return args
  }

  function renderComposerText() {
    const source = parseSourceRef(newSourceRef)
    if (source.table && source.key && selectedSourceValue) {
      return applyFormatSamples(newArgTemplate, mapRenderedArgs(newArgNames, newArgValues))
    }
    if (source.table && source.key) {
      return selectedSourceValue || newSourceRef || '-'
    }
    const directRef = parseSingleCsvReference(newValue)
    if (directRef) {
      return renderCsvReference(directRef) || newValue || '-'
    }
    const parsed = parseFormatCall(newValue)
    if (parsed) {
      const localRow = parsed.table === newSourceTable ? newSourceRows.find((row) => row.key === parsed.key) : null
      const template = localRow?.source || localRow?.target || newValue
      const names = formatArgumentNames(template)
      const values = {}
      parsed.args.forEach((argValue, index) => {
        values[names[index] || String(index)] = renderArgValue(argValue)
      })
      return applyFormatSamples(template, values)
    }
    return applyFormatSamples(newArgTemplate || newValue || '-', mapRenderedArgs(newArgNames, newArgValues))
  }

  function mapRenderedArgs(names, values) {
    const rendered = {}
    for (const name of names) {
      rendered[name] = renderArgValue(values[name] ?? '')
    }
    return rendered
  }

  function renderArgValue(value) {
    const parsed = parseFormatCall(value)
    if (!parsed) {
      const ref = parseSingleCsvReference(value)
      return ref ? renderCsvReference(ref) || value : value
    }
    const row = parsed.table === newSourceTable ? newSourceRows.find((item) => item.key === parsed.key) : null
    const template = row?.source || row?.target
    if (!template) return value
    const names = formatArgumentNames(template)
    const values = {}
    parsed.args.forEach((argValue, index) => {
      values[names[index] || String(index)] = renderArgValue(argValue)
    })
    return applyFormatSamples(template, values)
  }

  function parseSingleCsvReference(value) {
    const match = (value || '').trim().match(/^\[([A-Za-z0-9_.-]+)#([^\]\s]+)\]$/)
    if (!match) return null
    return { table: match[1], key: match[2] }
  }

  function renderCsvReference(ref) {
    if (ref.table === newSourceTable && ref.key === newSourceKey && newSourceValue) return newSourceValue
    if (ref.table !== newSourceTable) return ''
    const row = newSourceRows.find((item) => item.key === ref.key)
    return row?.source || row?.target || ''
  }

  function buildNewFormatValue() {
    if (!isFormatTable) return newValue
    const source = parseSourceRef(newSourceRef)
    if (source.table && source.key) {
      if (composerMode === 'arg' && !newArgNames.length) {
        return `[${source.table}#${source.key}]`
      }
      const args = newArgNames.map((name) => newArgValues[name] || '')
      return `[:[${source.table}#${source.key}]${args.length ? `::${args.join('::')}` : ''}:]`
    }
    return applyFormatSamples(newValue.trim(), newArgValues)
  }

  function valueToCreate() {
    return isFormatTable ? buildNewFormatValue() : newValue
  }

  function compactArgValue(value) {
    const text = value || ''
    if (!text) return 'empty'
    return text.length > 80 ? `${text.slice(0, 77)}...` : text
  }

  function buildNewIssueReport() {
    const issues = []
    const seen = new Set()
    collectComposerReferenceIssues(valueToCreate(), issues, seen)
    for (const value of Object.values(newArgValues)) {
      collectComposerReferenceIssues(value, issues, seen)
    }
    return issues
  }

  function collectComposerReferenceIssues(value, issues, seen) {
    for (const ref of csvReferenceTokens(value)) {
      const key = `csv:${ref.table}#${ref.key}`
      if (seen.has(key)) continue
      seen.add(key)
      const table = tables.find((item) => item.key === ref.table)
      if (!table) {
        issues.push({ level: 'error', text: `Reference table "${ref.table}" does not exist.` })
        continue
      }
      if (ref.table === newSourceTable) {
        if (!newSourceRows.some((row) => row.key === ref.key)) {
          issues.push({ level: 'error', text: `Reference "${ref.table}#${ref.key}" does not exist.` })
        }
      } else if (!completionItems.some((item) => item.kind === 'reference' && item.label === `${ref.table}#${ref.key}`)) {
        issues.push({ level: 'error', text: `Reference "${ref.table}#${ref.key}" does not exist.` })
      }
    }
    for (const ref of jsonReferenceTokens(value)) {
      const key = `json:${ref}`
      if (seen.has(key)) continue
      seen.add(key)
      if (!completionItems.some((item) => item.kind === 'json' && item.label === ref)) {
        issues.push({ level: 'error', text: `JSON reference "${ref}" does not exist.` })
      }
    }
  }

  function csvReferenceTokens(value) {
    const refs = []
    const pattern = /\[([A-Za-z0-9_.-]+)#([^\]\s]+)\]/g
    for (const match of (value || '').matchAll(pattern)) {
      refs.push({ table: match[1], key: match[2] })
    }
    return refs
  }

  function jsonReferenceTokens(value) {
    const refs = []
    const pattern = /\[json\.([^\]\s]+)\]/g
    for (const match of (value || '').matchAll(pattern)) {
      refs.push(match[1])
    }
    return refs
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
    if (table.is_translator) return 'Source files'
    if (table.is_format && table.output) return 'Final generators'
    if (table.is_format) return 'Format sources'
    if (table.stylize) return 'Styled reference dictionaries'
    return 'Other tables'
  }

  function tableDepth(table) {
    const source = table.key || table.path || ''
    const parts = source.split(/[/.]/).filter(Boolean)
    return Math.max(0, Math.min(5, parts.length - 1))
  }

  function groupTablesByCategory(items) {
    const order = [
      'Source files',
      'Final generators',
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

<svelte:window on:click={closeContextMenu} on:keydown={handleContextMenuKeydown} />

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
          <button class:active={role === 'developer'} on:click={() => { role = 'developer'; selectedRow = null; switchTab(tab) }}>Developer</button>
          <button class:active={role === 'translator'} on:click={() => { role = 'translator'; selectedRow = null; switchTab('editor') }}>Translator</button>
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
    <button class:active={tab === 'editor'} on:click={() => switchTab('editor')}>Editor</button>
    {#if role === 'developer'}
      <button class:active={tab === 'formats'} on:click={() => switchTab('formats')}>Formats</button>
    {/if}
    <button class:active={tab === 'references'} on:click={analyzeRefs}>References</button>
    <button class:active={tab === 'issues'} on:click={() => (tab = 'issues')}>Issues</button>
    <button class:active={tab === 'settings'} on:click={() => (tab = 'settings')}>Settings</button>
  </nav>

  {#if tab === 'editor' || tab === 'formats'}
    <section class="layout" style={layoutStyle}>
      <aside>
        <div class="pane-title">
          <span>{tab === 'formats' ? 'Format files' : 'Tables'}</span>
          <em>{visibleTables.length}</em>
        </div>
        <div class="table-search">
          <input placeholder={tab === 'formats' ? 'Search format files, generators, output' : 'Search tables, source, output'} bind:value={tableQuery} />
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
                <button class="table" style={`--level: ${tableDepth(table)}`} class:active={table.key === selectedTable} on:click={() => chooseTable(table)} on:contextmenu={(event) => openTableContextMenu(event, table)}>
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
          <button on:click={startCreateKey} disabled={!workspace || !selectedTable}>New</button>
        </div>
        <div class="grid">
          {#each filteredRows as row}
            <button class="row" class:active={selectedRow?.key === row.key} on:click={() => chooseRow(row)} on:dblclick={() => editRowFromGrid(row)} on:contextmenu={(event) => openRowContextMenu(event, row)}>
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
          {#if selectedRow}
            <div class="row-actions">
              <em>{isFormatTable ? 'format' : selectedLanguage}</em>
              <button on:click={startEditRow} disabled={!canEditText}>Edit</button>
              <button class="danger" on:click={deleteSelectedRow} disabled={!canEditStructure}>Delete</button>
            </div>
          {/if}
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
          <div class="table-info" role="button" tabindex="0" aria-label="Source file actions" on:contextmenu={(event) => activeTable && openTableContextMenu(event, activeTable)}>
            <span>{activeTable?.is_translator ? 'Source file' : 'Format file'}</span>
            <code>{activeTable?.path || '-'}</code>
            {#if activeTable?.output}
              <span>Final output</span>
              <code>{activeTable.output}</code>
            {/if}
          </div>
          <div class="field-label">Source</div>
          <div class="source-editor">
            <pre class="syntax-block editor-highlight" aria-hidden="true" style={`transform: translate(${-editorScrollLeft}px, ${-editorScrollTop}px)`}>{#each syntaxParts(draftValue) as part}<mark class="syntax-{part.type}">{part.value}</mark>{/each}</pre>
            <textarea bind:value={draftValue} on:input={refreshPreview} on:scroll={syncEditorScroll} spellcheck="false" disabled={!canEditText}></textarea>
          </div>

          <div class="field-label">Rendered</div>
          <div class="rendered rich-text">
            {#each renderedParts as part}
              <span class={part.classes} style={part.style}>{part.text}</span>
            {/each}
          </div>

          <div class="field-label">Format</div>
          {#if isFormatTable || formatArgNames.length}
            <div class="format-panel">
              {#if formatArgNames.length}
                <div class="sample-grid">
                  {#each formatArgNames as arg}
                    <label>
                      <span>{arg}</span>
                      <input value={formatSampleValues[arg] || ''} on:input={(event) => updateFormatSample(arg, event.currentTarget.value)} />
                    </label>
                  {/each}
                </div>
                <div>
                  <span>Sample result</span>
                  <div class="sample-result">
                    {#each sampledFormatParts as part}
                      <span class={part.classes} style={part.style}>{part.text}</span>
                    {/each}
                  </div>
                </div>
              {:else}
                <div>
                  <span>Sample args</span>
                  <code>No format arguments in this row.</code>
                </div>
              {/if}
            </div>
          {:else}
            <div class="disabled-section">No format arguments.</div>
          {/if}

          {#if rowStyleUsages.length}
            <div class="field-label">Styles used</div>
            <div class="style-usage-list">
              {#each rowStyleUsages as item}
                <div class="style-card compact">
                  <div>
                    <strong>{item.name}</strong>
                    <span>{item.tag}</span>
                  </div>
                  <p style={item.css}>{item.sample}</p>
                  <code>{styleConfigText(item.config)}</code>
                </div>
              {/each}
            </div>
          {/if}

          {#if preview?.diagnostics?.length}
            <div class="field-label">Validation</div>
            {#each preview.diagnostics as issue}
              <div class="issue error">{issue.message}</div>
            {/each}
          {/if}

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
      <div class="panel-header">
        <div>
          <h2>Styles</h2>
          <p>Available style definitions from the opened workspace.</p>
        </div>
      </div>
      {#if allStyles.length}
        <div class="style-catalog">
          {#each allStyles as item}
            <article class="style-card">
              <div>
                <strong>{item.name}</strong>
                <span>{item.theme}</span>
              </div>
              <p style={item.css}>{item.text}</p>
              <code>{styleConfigText(item.config)}</code>
            </article>
          {/each}
        </div>
      {:else}
        <div class="empty-state">
          <strong>No styles loaded</strong>
          <p>Open a workspace with `style.json` to inspect style samples.</p>
        </div>
      {/if}
    </section>
  {/if}

  {#if creatingKey}
    <div class="modal-backdrop" role="presentation" on:keydown={() => {}} on:wheel|preventDefault|stopPropagation on:pointerdown|stopPropagation={() => closeFloatingPanels()} on:click|stopPropagation>
      <section class="create-modal" role="dialog" aria-modal="true" tabindex="-1" on:keydown={() => {}} on:wheel|stopPropagation on:pointerdown|stopPropagation on:click={() => closeFloatingPanels()}>
        <div class="modal-header">
          <div>
            <h2>{composerMode === 'create' ? 'Create Key' : composerMode === 'row' ? 'Edit Value' : 'Edit Arg'}</h2>
            <p>{composerMode === 'arg' ? composerArg : selectedTable}</p>
          </div>
          <button on:click={closeComposer}>Close</button>
        </div>
        <div class="create-panel">
          {#if composerMode === 'create'}
            <div class="row-fields">
              <label>
                <span>Key</span>
                <input bind:value={newKey} placeholder="new_key" />
              </label>
              {#if !isFormatTable}
                <label>
                  <span>Id</span>
                  <input bind:value={newId} placeholder="optional" />
                </label>
              {/if}
            </div>
          {:else if !isFormatTable && composerMode === 'row'}
            <div class="row-fields">
              <label>
                <span>Id</span>
                <input bind:value={newId} placeholder="optional" />
              </label>
            </div>
          {/if}

          {#if isFormatTable}
            <label>
              <span>Source</span>
              <div class="combo" role="presentation" on:keydown={handleSourceRefKeydown} on:click|stopPropagation>
                <input value={newSourceRef} on:focus={() => { sourceRefOpen = true; sourceRefIndex = 0 }} on:input={(event) => { sourceRefOpen = true; sourceRefIndex = 0; updateSourceRef(event.currentTarget.value) }} placeholder="table#key or leave empty for source string" />
                {#if sourceRefOpen}
                  <div class="combo-menu">
                    {#each sourceRefOptions as item, index}
                      <button class:active={index === sourceRefIndex} on:mouseenter={() => (sourceRefIndex = index)} on:click={() => chooseSourceOption(item)}>
                        <strong>{item.label}</strong>
                        <span>{item.value}</span>
                      </button>
                    {:else}
                      <div class="combo-empty">No source refs</div>
                    {/each}
                  </div>
                {/if}
              </div>
            </label>
            <div class="source syntax-block">
              {#each syntaxParts(selectedSourceValue || 'Choose table#key or type a source string manually below.') as part}
                <mark class="syntax-{part.type}">{part.value}</mark>
              {/each}
            </div>
            {#if newArgNames.length}
              <div class="field-label inline">Args</div>
              <div class="arg-builder">
                {#each newArgNames as arg}
                  <div class="arg-row" class:nested={nestedArgNames(newArgValues[arg]).length}>
                    <span>{arg}</span>
                    <input value={newArgValues[arg] || ''} on:input={(event) => updateNewArg(arg, event.currentTarget.value)} placeholder="Sample or raw arg value" />
                    <code>{compactArgValue(newArgValues[arg])}</code>
                    <div class="mini-actions">
                      <button on:click={() => startEditArg(arg)}>Edit</button>
                    </div>
                  </div>
                {/each}
              </div>
            {/if}
            <label>
              <span>{newSourceRef ? 'Manual override' : 'Source string'}</span>
              <textarea bind:value={newValue} placeholder="Type the raw source string here when not using table#key."></textarea>
            </label>
            <div class="field-label inline">Rendered</div>
            <div class="rendered rich-text">
              {#each newPreviewParts as part}
                <span class={part.classes} style={part.style}>{part.text}</span>
              {/each}
            </div>
            <div class="field-label inline">Issue report</div>
            {#if newIssueReport.length}
              <div class="new-issue-report">
                {#each newIssueReport as issue}
                  <div class:warning={issue.level === 'warning'} class:error={issue.level === 'error'}>{issue.text}</div>
                {/each}
              </div>
            {:else}
              <div class="issue ok">Ready to create.</div>
            {/if}
          {:else}
            <textarea bind:value={newValue} placeholder="Type the source string for this key."></textarea>
            <div class="field-label inline">Rendered</div>
            <div class="rendered rich-text">
              {#each newPreviewParts as part}
                <span class={part.classes} style={part.style}>{part.text}</span>
              {/each}
            </div>
            <div class="field-label inline">Issue report</div>
            {#if newIssueReport.length}
              <div class="new-issue-report">
                {#each newIssueReport as issue}
                  <div class:warning={issue.level === 'warning'} class:error={issue.level === 'error'}>{issue.text}</div>
                {/each}
              </div>
            {:else}
              <div class="issue ok">Ready to create.</div>
            {/if}
          {/if}
        </div>
        <div class="modal-actions">
          <button class="primary" on:click={createKey}>{composerMode === 'create' ? 'Create key' : 'Save'}</button>
          <button on:click={closeComposer}>Cancel</button>
        </div>
      </section>
    </div>
  {/if}

  {#if contextMenu}
    <div
      class="context-menu"
      style={`left: ${contextMenu.x}px; top: ${contextMenu.y}px`}
      role="menu"
      tabindex="-1"
      on:click|stopPropagation
      on:keydown={handleContextMenuKeydown}
      on:contextmenu|preventDefault|stopPropagation
    >
      {#if contextMenu.type === 'row'}
        <button role="menuitem" on:click={() => duplicateRowFromMenu()}>Duplicate key</button>
        <button role="menuitem" on:click={() => editRowFromMenu()}>Edit key</button>
        <button role="menuitem" class="danger-action" on:click={() => deleteRowFromMenu()} disabled={!canEditStructure}>Delete key</button>
      {:else if contextMenu.type === 'table'}
        <button role="menuitem" on:click={() => openTableSourceFromMenu()} disabled={!contextMenu.table?.path}>Open source in file explorer</button>
        <button role="menuitem" on:click={() => { closeContextMenu(); chooseTable(contextMenu.table) }}>Select source file</button>
      {/if}
    </div>
  {/if}

  <footer>{log}</footer>
</main>
