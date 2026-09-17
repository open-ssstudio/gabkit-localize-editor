<script>
  import { onMount, tick } from 'svelte'
  import { convertFileSrc } from '@tauri-apps/api/core'
  import { open } from '@tauri-apps/plugin-dialog'
  import Icon from './lib/components/Icon.svelte'
  import FocusRail from './lib/components/FocusRail.svelte'
  import NotificationStack from './lib/components/NotificationStack.svelte'
  import { invokeCommand as invoke } from './lib/api/tauriClient.js'
  import { fuzzyFilter, normalizeSearchText, nucleoScoreEntries, searchTerms } from './lib/utils/fuzzy.js'
  import {
    applyJsonCompletion,
    findJsonCompletionContext,
    jsonCompletionDescription,
    jsonCompletionItemsFromFiles,
    jsonCompletionOptions as buildJsonCompletionOptions
  } from './lib/utils/jsonCompletion.js'
  import { findJsonPathPosition, findJsonSearchMatches, jsonSyntaxParts, lineAtOffset, parseJsonText, prettyJson } from './lib/utils/jsonEditor.js'
  import { booleanSelectionState } from './lib/utils/entryProperties.js'
  import { affectedRefreshDrafts, contextualRefreshTarget, refreshedSelection, workflowHasChanges } from './lib/utils/refreshContext.js'
  import { defaultTableLanguage } from './lib/utils/tableLanguage.js'
  import { virtualWindow } from './lib/utils/virtualList.js'

  const JSON_EDITOR_LINE_HEIGHT = 19.8
  const JSON_EDITOR_PADDING_TOP = 14
  const JSON_EDITOR_OVERSCAN = 8
  const COMMAND_PALETTE_ITEM_HEIGHT = 50
  const COMMAND_PALETTE_OVERSCAN = 6
  const CHANGE_GRID_ROW_HEIGHT = 112
  const CHANGE_GRID_OVERSCAN = 8
  const themeOptions = [
    { id: 'lokate-studio', label: 'Lokate Studio' },
    { id: 'catppuccin', label: 'Catppuccin Mocha' },
    { id: 'catppuccin-macchiato', label: 'Catppuccin Macchiato' },
    { id: 'catppuccin-frappe', label: 'Catppuccin Frappe' },
    { id: 'catppuccin-latte', label: 'Catppuccin Latte' },
    { id: 'rose-pine', label: 'Rose Pine' },
    { id: 'tokyo-night', label: 'Tokyo Night' },
    { id: 'nord', label: 'Nord' },
    { id: 'dark', label: 'Modern dark' },
    { id: 'light', label: 'Modern light' }
  ]
  const fallbackAiModelOptions = [
    { id: 'gpt-5.4-mini', label: 'GPT-5.4 Mini' },
    { id: 'gpt-5.4', label: 'GPT-5.4' },
    { id: 'gpt-5.3-codex', label: 'GPT-5.3 Codex' },
    { id: 'gpt-5.2', label: 'GPT-5.2' }
  ]
  let aiModelOptions = [...fallbackAiModelOptions]
  const openAiApiKeysUrl = 'https://platform.openai.com/api-keys'
  const recentWorkspacesKey = 'lokate-recent-workspaces'
  const recentCommandPaletteKey = 'lokate-recent-command-palette'
  const railCollapsedKey = 'lokate-focus-rail-collapsed'
  const maxRecentWorkspaces = 6
  const maxRecentCommands = 20
  const syntaxPartsCache = new Map()
  const syntaxPartsCacheLimit = 1200
  const productionTextPartsCache = new Map()
  const productionTextPartsCacheLimit = 800
  const contextMenuWidth = 260
  const contextMenuViewportPadding = 8
  const settingsCommandSections = [
    { id: 'ai', label: 'AI', keywords: 'openai key model endpoint api' },
    { id: 'glossary', label: 'Glossary', keywords: 'terms terminology translations' },
    { id: 'context', label: 'Game Context', keywords: 'tone lore rules ai context' },
    { id: 'aliases', label: 'Aliases', keywords: 'shortcut reference expand insert' },
    { id: 'appearance', label: 'Appearance', keywords: 'theme color mode' }
  ]
  const commandPaletteCategoryOptions = [
    { id: 'all', label: 'All' },
    { id: 'actions', label: 'Actions' },
    { id: 'keys', label: 'Keys' },
    { id: 'json', label: 'JSON' },
    { id: 'sprites', label: 'Sprites' },
    { id: 'styles', label: 'Styles' }
  ]

  const storedTheme = typeof localStorage !== 'undefined' ? localStorage.getItem('lokate-theme') : null
  const storedRecentWorkspaces = readRecentWorkspaces()
  const storedRecentCommands = readRecentCommands()
  const storedRailCollapsed = typeof localStorage !== 'undefined' && localStorage.getItem(railCollapsedKey) === 'true'
  let workspace = ''
  let theme = themeOptions.some((item) => item.id === storedTheme) ? storedTheme : 'light'
  let role = 'developer'
  let tab = 'home'
  let railCollapsed = storedRailCollapsed
  let tableBrowserOpen = false
  let editorContextOpen = false
  let editorContextDialog = null
  let editorContextTrigger = null
  let state = null
  let externalCsvEdit = null
  let externalCsvEditError = ''
  let externalCsvDecisionOpen = false
  let externalCsvDecisionDialog = null
  let refreshConfirmationOpen = false
  let refreshConfirmationDialog = null
  let refreshTrigger = null
  let pendingRefreshTarget = null
  let pendingRefreshDrafts = []
  let refreshing = false
  let starterWorkspaceOpen = false
  let starterWorkspaceDialog = null
  let starterWorkspaceTrigger = null
  let starterWorkspaceNameInput = null
  let starterWorkspaceName = 'pocket-garden-localization'
  let starterWorkspaceParent = ''
  let starterWorkspaceError = ''
  let starterWorkspaceCreating = false
  let newTableDialogOpen = false
  let newTableDialog = null
  let newTableTrigger = null
  let newTableKeyInput = null
  let newTablePathInput = null
  let newTableOutputInput = null
  let newTableLinkableTypeInput = null
  let newTableLinkSourceTypeInput = null
  let newTableKind = 'translator'
  let newTableKey = ''
  let newTablePath = ''
  let newTableOutputEnabled = false
  let newTableOutput = ''
  let newTableStyle = ''
  let newTableAdvancedOpen = false
  let newTableLinkableEnabled = false
  let newTableLinkableType = ''
  let newTableLinkSourceEnabled = false
  let newTableLinkSourceType = ''
  let newTablePathEdited = false
  let newTableOutputEdited = false
  let newTableError = ''
  let newTableErrorField = ''
  let newTableSubmitting = false
  let tables = []
  let selectedTable = ''
  let selectedLanguage = ''
  let renderLanguage = ''
  let composerRenderLanguage = ''
  let rows = []
  let rowsTable = ''
  let rowInspectToken = 0
  let selectedRow = null
  let selectedStringRowIds = {}
  let rowSelectionContext = ''
  let lastStringSelectionKey = ''
  let stringSelectionDrag = null
  let suppressStringSelectionClick = false
  let stringRowFilter = 'all'
  let bulkLanguageScope = ''
  let bulkContextPreview = ''
  let draftKey = ''
  let draftId = ''
  let draftValue = ''
  let preview = null
  let rowRefs = null
  let referenceKeyInput = ''
  let referenceFocus = null
  let referenceKeyOpen = false
  let referenceKeyIndex = 0
  let status = 'Todo'
  let comment = ''
  let context = ''
  let savedWorkflow = { status: 'Todo', comment: '', context: '' }
  let query = ''
  let tableQuery = ''
  let tableSearchInput = null
  let rowSearchInput = null
  let referenceSearchInput = null
  let issueSearchInput = null
  let packagePath = ''
  let log = 'Open a workspace path to begin.'
  let lastNotifiedLog = ''
  let notifications = []
  let gitignoreNotice = null
  let gitignoreNoticeSaving = false
  let nextNotificationId = 1
  let tokenUsageLog = []
  let busy = false
  let aiOperation = null
  let aiOperationDialog = null
  let collapsedCategories = {}
  let collapsedIssueGroups = {}
  let selectedIssueIds = {}
  let pendingQuickFixChanges = []
  let quickFixModalOpen = false
  let issueSearch = ''
  let issueGroupBy = 'severity'
  let issueSort = 'severity'
  let formatSampleValues = {}
  let styleDirty = false
  let savedStyles = {}
  let styleSearch = ''
  let styleSearchInput = null
  let selectedStyleName = ''
  let creatingStyle = false
  let newStyleName = ''
  let newStyleNameInput = null
  let creatingKey = false
  let composerMode = 'create'
  let composerArg = ''
  let composerParent = null
  let composerLanguageValues = {}
  let createTableQuery = ''
  let createTablePickerOpen = false
  let createTableIndex = 0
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
  let argRenderedValues = {}
  let formatGroups = []
  let formatGroupArgPreviews = {}
  let nextFormatGroupId = 1
  let activeFormatGroupId = null
  let useManualOverride = false
  let composerRenderedText = '-'
  let composerRenderToken = 0
  let argRenderToken = 0
  let completionItems = []
  let localCompletionItems = []
  let completionItemsLoaded = false
  let completionItemsLoading = null
  let completionItemsVersion = 0
  let jsonCompletion = null
  let jsonCompletionIndex = 0
  let spriteEntries = []
  let spriteEntriesLoaded = false
  let spriteEntriesLoading = null
  let spriteCatalogVersion = 0
  let spriteCatalog = {}
  let jsonFiles = []
  let jsonFilesLoaded = false
  let jsonFilesLoading = null
  let selectedJsonKey = ''
  let jsonDraft = null
  let jsonTextDraft = ''
  let jsonSearch = ''
  let jsonPathSearch = ''
  let jsonFileSearchInput = null
  let jsonTextSearchInput = null
  let selectedJsonPath = []
  let expandedJsonPaths = { '': true }
  let jsonEditorScrollTop = 0
  let jsonEditorScrollLeft = 0
  let jsonEditorHeight = 520
  let jsonActiveLine = 1
  let jsonEditorTextarea = null
  let jsonParseResult = { ok: true, value: null, error: '' }
  let jsonValidationTimer = null
  let jsonSearchMatches = []
  let jsonSearchMatchIndex = -1
  let jsonSearchTimer = null
  let jsonNavigationHint = ''
  let spriteSearch = ''
  let spriteSearchInput = null
  let selectedSpriteName = ''
  let sourceRefOpen = false
  let sourceRefIndex = 0
  let editorScrollTop = 0
  let editorScrollLeft = 0
  let contextMenu = null
  let commandPaletteOpen = false
  let commandPaletteQuery = ''
  let commandPaletteCategory = 'all'
  let commandPaletteIndex = 0
  let commandPaletteInput = null
  let commandPaletteResults = null
  let commandPaletteScrollTop = 0
  let commandPaletteResultsHeight = 420
  let commandPaletteFocusToken = 0
  let commandPaletteCompletionItems = []
  let commandPaletteCompletionQuery = ''
  let commandPaletteCompletionTimer = null
  let commandPaletteCompletionToken = 0
  let workspaceActions = null
  let leftWidth = 300
  let rightWidth = 430
  let navigationHistory = []
  let navigationHistoryIndex = -1
  let undoState = { can_undo: false, can_redo: false, undo: null, redo: null }
  let undoHistoryItems = []
  let staleState = null
  let releases = []
  let selectedRelease = ''
  let releaseVersion = ''
  let releaseNote = ''
  let releaseDiffResult = null
  let changesSummary = null
  let changesMode = 'attention'
  let changesStatus = 'all'
  let reviewCellsExpanded = false
  let updateScanAfterPublish = true
  let changeGridScrollTop = 0
  let changeGridHeight = 520
  let changeRowValues = {}
  let changeValueHydrationTimer = null
  let changeValueHydrationToken = 0
  let lastHydratedChangeKey = ''
  let selectedDiffRow = null
  let publishModalOpen = false
  let keyHistoryState = null
  let aiDrafts = []
  let activeAiDraft = null
  let aiContextPreview = ''
  let aiModel = ''
  let changeRowDetails = {}
  let settingsCategory = 'ai'
  let appSettings = {
    ai_provider: 'openai_api',
    openai_api_key: '',
    openai_model: 'gpt-5.4-mini',
    openai_base_url: 'https://api.openai.com/v1',
    chatgpt_model: ''
  }
  let appSettingsDirty = false
  let showApiKey = false
  let chatgptAccount = {
    signed_in: false,
    auth_mode: null,
    email: null,
    plan_type: null,
    requires_openai_auth: false
  }
  let chatgptStatusError = ''
  let chatgptLoginPending = false
  let chatgptLoginPollAttempt = 0
  let aiModelsLoading = false
  let glossaryState = { terms: [] }
  let glossaryDirty = false
  let selectedGlossaryTermIds = {}
  let gameContextText = ''
  let gameContextDirty = false
  let referenceAliases = []
  let referenceAliasDirty = false
  let aliasSearch = ''
  let aliasExpandOpen = false
  let aliasExpandIndex = 0
  let aliasExpandEditingIndex = -1
  let aliasExpandRemoteItems = []
  let aliasExpandLoading = false
  let aliasExpandRequestToken = 0
  let aliasExpandTimer = null
  let selectedAiDraftIds = {}
  let selectedAiCellIds = {}
  let selectedBaselineCellIds = {}
  let draftSelectionDrag = null
  let recentWorkspaces = sanitizeRecentWorkspaces(storedRecentWorkspaces)
  let recentCommandIds = Array.isArray(storedRecentCommands) ? storedRecentCommands.filter((item) => typeof item === 'string') : []
  let stylizedPreviewEnabled = false
  let stylizedPreviewBaseTable = ''
  let styleVersion = 0

  $: openedWorkspacePath = workspacePathWithoutCanonicalPrefix(state?.path || workspace)
  $: openedWorkspaceName = workspaceName(openedWorkspacePath)
  $: recentWorkspaceOptions = otherRecentWorkspaces(recentWorkspaces, openedWorkspacePath)
  $: rowSearchItems = rows.map((row) => ({
    item: row,
    search: `${row.key} ${row.id || ''} ${row.source || ''} ${row.target || ''}`.toLowerCase()
  }))
  $: mergedCompletionItems = mergeCompletionItems(completionItems, localCompletionItems)
  $: completionSearchItems = mergedCompletionItems.map((item) => ({
    item,
    search: `${item.kind} ${item.label} ${item.value}`.toLowerCase()
  }))
  $: aliasCompletionItems = referenceAliases.map((alias) => ({
    kind: 'alias',
    label: `@${alias.shortcut}`,
    value: normalizeAliasValue(alias.value),
    preview: normalizeAliasValue(alias.value),
    note: alias.note || ''
  }))
  $: referenceCompletionSearchItems = completionSearchItems.filter((entry) => entry.item.kind === 'reference')
  $: sourceCompletionSearchItems = [
    ...completionSearchItems.filter((entry) => entry.item.kind === 'reference' || entry.item.kind === 'json'),
    ...aliasCompletionItems.map((item) => ({
      item,
      search: `${item.kind} ${item.label} ${item.value} ${item.preview} ${item.note || ''}`.toLowerCase()
    }))
  ]
  $: aliasExpandCompletionSearchItems = completionSearchItems.filter((entry) => entry.item.kind === 'reference' || entry.item.kind === 'json')
  $: aliasExpandRemoteSearchItems = mergeCompletionItems(aliasExpandRemoteItems, localCompletionItems)
    .filter((item) => item.kind === 'reference' || item.kind === 'json')
    .map((item) => ({
      item,
      search: `${item.kind} ${item.label} ${item.value} ${item.preview || ''}`.toLowerCase()
    }))
  $: aliasExpandLocalSearchItems = buildAliasExpandLocalSearchItems(rows, rowsTable || selectedTable)
  $: completionItemLookup = buildCompletionItemLookup(mergedCompletionItems)
  $: loadedJsonCompletionItems = jsonCompletionItemsFromFiles(jsonFiles)
  $: jsonCompletionSourceItems = mergeCompletionItems(completionItems, loadedJsonCompletionItems)
  $: activeJsonCompletionOptions = jsonCompletion
    ? buildJsonCompletionOptions(jsonCompletionSourceItems, jsonCompletion.context)
    : []
  $: clampJsonCompletionIndex(activeJsonCompletionOptions.length)
  $: tableSearchItems = selectableTablesForTab(tab)
    .map((table) => ({
      item: table,
      search: `${table.key} ${table.path || ''} ${table.output || ''}`.toLowerCase()
    }))
  $: visibleTables = fuzzyFilter(tableSearchItems, tableQuery, 600)
  $: tableCategories = groupTablesByCategory(visibleTables)
  $: activeTable = tables.find((table) => table.key === selectedTable)
  $: stylizePreviewPair = findStylizeVariantPair(activeTable)
  $: {
    const activeKey = activeTable?.key || ''
    if (activeKey !== stylizedPreviewBaseTable) {
      stylizedPreviewBaseTable = activeKey
      stylizedPreviewEnabled = !!activeTable?.stylize
    }
  }
  $: stylizePreviewTable = previewTableKeyForStylize(stylizedPreviewEnabled, activeTable)
  $: languages = activeTable?.languages || state?.languages || []
  $: sourceLanguage = state?.source_language || languages[0] || ''
  $: workspaceWritesLocked = !!externalCsvEdit
  $: canEditStructure = role === 'developer' && !workspaceWritesLocked
  $: canEditText = (role === 'developer' || activeTable?.is_translator) && !workspaceWritesLocked
  $: isFormatTable = activeTable?.is_format
  $: editableValue = isFormatTable ? selectedRow?.format || '' : selectedRow?.values?.[selectedLanguage] || ''
  $: selectedRowDirty = !!selectedRow && (
    draftKey !== selectedRow.key
    || draftId !== (selectedRow.id || '')
    || draftValue !== editableValue
  )
  $: workflowDirty = !!selectedRow && workflowHasChanges(savedWorkflow, { status, comment, context })
  $: refreshTarget = contextualRefreshTarget(tab, selectedTable)
  $: refreshActionLabel = refreshTarget.scope === 'table'
    ? `Refresh current table: ${refreshTarget.table}`
    : 'Refresh workspace'
  $: sessionChangedStringRowIds = new Set(
    undoHistoryItems
      .filter((item) => item.state === 'undoable')
      .flatMap((item) => item.transaction?.affected || [])
      .filter((item) => item.kind === 'row'
        && item.table === selectedTable
        && (item.created || item.changed_languages?.includes(sourceLanguage)))
      .map((item) => item.key)
      .filter(Boolean)
  )
  $: missingStringRowCount = rows.filter((row) => row.missing_languages?.length).length
  $: changedSessionStringRowCount = rows.filter((row) => sessionChangedStringRowIds.has(row.key)).length
  $: dynamicStringRowCount = rows.filter((row) => row.is_dynamic).length
  $: filterEligibleRowSearchItems = rowSearchItems.filter(({ item }) => tab !== 'editor'
    || stringRowFilter === 'all'
    || (stringRowFilter === 'missing' && item.missing_languages?.length)
    || (stringRowFilter === 'session' && sessionChangedStringRowIds.has(item.key))
    || (stringRowFilter === 'dynamic' && item.is_dynamic))
  $: filteredRows = fuzzyFilter(filterEligibleRowSearchItems, query, 400)
  $: selectedStringRows = rows.filter((row) => selectedStringRowIds[row.key])
  $: selectedStringRowCount = selectedStringRows.length
  $: selectedDynamicState = booleanSelectionState(selectedStringRows, 'is_dynamic')
  $: selectedLinkState = booleanSelectionState(selectedStringRows, 'is_link')
  $: selectedDynamicStringRowCount = selectedDynamicState.enabled
  $: selectedLinkStringRowCount = selectedLinkState.enabled
  $: selectedDynamicStringRowsMixed = selectedDynamicState.mixed
  $: selectedLinkStringRowsMixed = selectedLinkState.mixed
  $: multiStringSelectionActive = tab === 'editor' && selectedStringRowCount >= 2
  $: visibleSelectedStringCount = tab === 'editor'
    ? filteredRows.filter((row) => selectedStringRowIds[row.key]).length
    : 0
  $: allVisibleStringsSelected = tab === 'editor' && filteredRows.length > 0 && visibleSelectedStringCount === filteredRows.length
  $: someVisibleStringsSelected = visibleSelectedStringCount > 0 && !allVisibleStringsSelected
  $: bulkTargetLanguages = tab === 'editor' ? languages.filter((language) => language !== sourceLanguage) : []
  $: if (tab === 'editor' && bulkTargetLanguages.length && bulkLanguageScope !== '*' && !bulkTargetLanguages.includes(bulkLanguageScope)) {
    bulkLanguageScope = bulkTargetLanguages.includes(selectedLanguage) ? selectedLanguage : bulkTargetLanguages[0]
  }
  $: bulkSelectedLanguages = bulkLanguageScope === '*' ? bulkTargetLanguages : bulkTargetLanguages.filter((language) => language === bulkLanguageScope)
  $: bulkAiCells = multiStringSelectionActive
    ? selectedStringRows.flatMap((row) => bulkSelectedLanguages.map((language) => ({ table: selectedTable, key: row.key, language })))
    : []
  $: pendingAiCellIds = new Set(pendingAiDrafts.map((draft) => cellKey(draft.table, draft.key, draft.language)))
  $: bulkRequestableAiCellCount = bulkAiCells.filter((cell) => !pendingAiCellIds.has(cellKey(cell.table, cell.key, cell.language))).length
  $: {
    const nextSelectionContext = tab === 'editor' ? selectedTable : ''
    if (nextSelectionContext !== rowSelectionContext) {
      rowSelectionContext = nextSelectionContext
      selectedStringRowIds = {}
      lastStringSelectionKey = ''
      bulkLanguageScope = ''
      bulkContextPreview = ''
    }
  }
  $: layoutStyle = `--translation-details-width: ${rightWidth}px`
  $: issuesActive = tab === 'issues'
  $: changesActive = tab === 'changes'
  $: rawVisibleIssues = issuesActive ? filterIssues(state?.validation?.diagnostics || [], issueSearch) : []
  $: visibleIssues = mergeLanguageIssues(rawVisibleIssues)
  $: issueGroups = groupIssues(visibleIssues, issueGroupBy, issueSort)
  $: issueSummary = summarizeIssues(mergeLanguageIssues(filterIssues(state?.validation?.diagnostics || [], '')))
  $: quickFixableIssues = visibleIssues.filter((issue) => issueQuickFix(issue))
  $: selectedIssues = visibleIssues.filter((issue) => selectedIssueIds[issueId(issue)])
  $: selectedQuickFixableIssues = selectedIssues.filter((issue) => issueQuickFix(issue))
  $: formatTemplate = preview?.output_value || draftValue || ''
  $: formatArgNames = formatArgumentNames(formatTemplate)
  $: syncFormatSampleValues(formatArgNames)
  $: sampledFormatValue = applyFormatSamples(formatTemplate, formatSampleValues)
  $: sampledFormatParts = productionTextParts(sampledFormatValue)
  $: renderLanguages = languages.length ? languages : state?.languages || []
  $: activeRenderLanguage = renderLanguages.includes(renderLanguage)
    ? renderLanguage
    : renderLanguages.includes(selectedLanguage)
    ? selectedLanguage
    : sourceLanguage
  $: activeComposerRenderLanguage = renderLanguages.includes(composerRenderLanguage)
    ? composerRenderLanguage
    : activeRenderLanguage
  $: renderedParts = productionTextParts(preview?.output_value || '-')
  $: allStyles = flattenStyles(state?.styles)
  $: filteredStyles = filterStyles(allStyles, styleSearch)
  $: if (state && allStyles.length && !allStyles.some((item) => item.name === selectedStyleName)) selectedStyleName = allStyles[0].name
  $: selectedStyle = allStyles.find((item) => item.name === selectedStyleName) || null
  $: selectedGlossaryTermIndexes = Object.keys(selectedGlossaryTermIds)
    .map((value) => Number(value))
    .filter((index) => Number.isInteger(index) && selectedGlossaryTermIds[index] && index >= 0 && index < (glossaryState.terms || []).length)
    .sort((left, right) => left - right)
  $: selectedGlossaryTermCount = selectedGlossaryTermIndexes.length
  $: referenceAliasLookup = buildReferenceAliasLookup(referenceAliases)
  $: filteredReferenceAliases = filterReferenceAliases(referenceAliases, aliasSearch)
  $: aliasExpandQuery = aliasExpandEditingIndex >= 0 ? referenceAliases[aliasExpandEditingIndex]?.value || '' : ''
  $: aliasExpandOptions = aliasExpandOpen
    ? filterAliasExpandOptions(
      aliasExpandEditingIndex,
      aliasExpandQuery,
      aliasExpandRemoteSearchItems,
      aliasExpandCompletionSearchItems,
      aliasExpandLocalSearchItems
    )
    : []
  $: clampAliasExpandIndex(aliasExpandOptions.length)
  $: spriteCatalog = buildSpriteCatalog(spriteEntries, workspace)
  $: spritesWithUrls = Object.values(spriteCatalog)
  $: selectedJsonFile = jsonFiles.find((file) => file.key === selectedJsonKey)
  $: jsonDirty = selectedJsonFile ? jsonTextDraft !== prettyJson(selectedJsonFile.value) : false
  $: jsonLines = jsonTextDraft ? jsonTextDraft.split('\n') : ['']
  $: jsonLineCount = jsonLines.length
  $: jsonVirtualWindow = virtualWindow({
    total: jsonLineCount,
    itemHeight: JSON_EDITOR_LINE_HEIGHT,
    viewportHeight: jsonEditorHeight,
    scrollTop: jsonEditorScrollTop,
    overscan: JSON_EDITOR_OVERSCAN,
    fallbackHeight: 520
  })
  $: jsonVisibleStartIndex = jsonVirtualWindow.start
  $: jsonVisibleEndIndex = jsonVirtualWindow.end
  $: jsonVisibleLines = jsonLines.slice(jsonVisibleStartIndex, jsonVisibleEndIndex)
  $: jsonVisibleText = jsonVisibleLines.join('\n')
  $: jsonVisibleLineNumbers = jsonVisibleLines.map((_, index) => jsonVisibleStartIndex + index + 1)
  $: jsonVisibleTextTop = jsonVirtualWindow.offset - jsonEditorScrollTop
  $: jsonVisibleGutterTop = JSON_EDITOR_PADDING_TOP + jsonVirtualWindow.offset - jsonEditorScrollTop
  $: jsonActiveLineTop = JSON_EDITOR_PADDING_TOP + (jsonActiveLine - 1) * JSON_EDITOR_LINE_HEIGHT - jsonEditorScrollTop
  $: filteredJsonFiles = tab === 'json'
    ? jsonFiles.filter((file) => !jsonSearch.trim() || `${file.key} ${file.path}`.toLowerCase().includes(jsonSearch.trim().toLowerCase()))
    : []
  $: filteredSprites = tab === 'sprites' || (commandPaletteOpen && commandPaletteCategory === 'sprites')
    ? spritesWithUrls.filter((sprite) => !spriteSearch.trim() || `${sprite.name} ${sprite.sheet_path} ${sprite.image_path}`.toLowerCase().includes(spriteSearch.trim().toLowerCase()))
    : []
  $: selectedSprite = spriteCatalog[selectedSpriteName]
  $: canNavigateBack = navigationHistoryIndex > 0
  $: canNavigateForward = navigationHistoryIndex > -1 && navigationHistoryIndex < navigationHistory.length - 1
  $: currentRowDrafts = aiDrafts.filter((draft) => draft.table === selectedTable && draft.key === selectedRow?.key)
  $: pendingCurrentDrafts = currentRowDrafts.filter((draft) => draft.status === 'pending')
  $: pendingAiDrafts = aiDrafts.filter((draft) => draft.status === 'pending')
  $: rawChangeGridRows = changesActive
    ? mergePendingDraftRows(
        changesSummary?.rows || buildChangeGridRows(releaseDiffResult, staleState, changeRowDetails, state?.languages || []),
        pendingAiDrafts,
        state?.languages || []
      )
    : []
  $: changeGridRows = changesActive ? filterChangeRows(rawChangeGridRows, changesMode, !!selectedRelease, changesStatus) : []
  $: changeVirtualWindow = virtualWindow({
    total: changeGridRows.length,
    itemHeight: CHANGE_GRID_ROW_HEIGHT,
    viewportHeight: changeGridHeight,
    scrollTop: changeGridScrollTop,
    overscan: CHANGE_GRID_OVERSCAN,
    fallbackHeight: 520
  })
  $: visibleChangeRows = changeGridRows.slice(changeVirtualWindow.start, changeVirtualWindow.end)
  $: renderedChangeRows = reviewCellsExpanded ? changeGridRows : visibleChangeRows
  $: activeDiffRow = selectedDiffRow || changeGridRows[0] || null
  $: changedKeyIds = changesActive ? new Set(rawChangeGridRows.map((row) => changeKeyId(row))) : new Set()
  $: changeGridKeyIds = new Set(changeGridRows.map((row) => changeKeyId(row)))
  $: staleChangedCells = changesActive ? buildSummaryAiCandidateCells(changesSummary, changeGridKeyIds, sourceLanguage) : []
  $: changeGridLanguages = changeGridLanguageColumns(changeGridRows, state?.languages || [])
  $: pendingDraftByCell = changesActive ? buildDraftByCellMap(pendingAiDrafts) : {}
  $: staleCellByKey = changesActive ? buildStaleCellMap(staleState) : {}
  $: changedPendingAiDrafts = changesActive ? pendingAiDrafts.filter((draft) => changeGridKeyIds.has(changeKeyId(draft))) : []
  $: selectedAiDrafts = changedPendingAiDrafts.filter((draft) => selectedAiDraftIds[draft.draft_id])
  $: selectedAiCells = staleChangedCells.filter((cell) => selectedAiCellIds[cellKey(cell.table, cell.key, cell.language)])
  $: selectedBaselineCells = changesActive ? buildSelectedBaselineCells(rawChangeGridRows, selectedBaselineCellIds) : []
  $: hasReviewSelection = !!(selectedAiDrafts.length || selectedAiCells.length || selectedBaselineCells.length)
  $: reviewCanUpdateAll = !!(changesSummary?.external_edits || changesSummary?.rows_changed)
  $: reviewHasMoreActions = !!(!staleState?.initialized || reviewCanUpdateAll || staleChangedCells.length)
  $: if (changesActive) scheduleChangeRowHydration(renderedChangeRows)
  $: if (log && log !== lastNotifiedLog) {
    lastNotifiedLog = log
    pushNotification(log, notificationKindForMessage(log))
  }
  $: sourceTables = dedupeEditorTables(tables.filter((table) => table.is_translator))
  $: formatTables = tables.filter((table) => table.is_format)
  $: commandPaletteItems = commandPaletteOpen
    ? (
      workspace,
      role,
      tab,
      settingsCategory,
      appSettingsDirty,
      glossaryDirty,
      gameContextDirty,
      referenceAliasDirty,
      referenceAliases,
      styleDirty,
      creatingKey,
      selectedRow,
      selectedTable,
      selectedLanguage,
      activeTable,
      canEditText,
      visibleTables,
      filteredRows,
      commandPaletteCompletionItems,
      jsonFiles,
      spritesWithUrls,
      allStyles,
      state?.validation,
      issueSummary,
      staleState,
      undoState,
      canNavigateBack,
      canNavigateForward,
      selectedJsonKey,
      jsonDirty,
      jsonParseResult,
      recentWorkspaces,
      recentCommandIds,
      commandPaletteCategory,
      buildCommandPaletteItems()
    )
    : []
  $: filteredCommandPaletteItems = commandPaletteOpen ? fuzzyCommandPaletteItems(commandPaletteItems, commandPaletteQuery, 120, commandPaletteCategory) : []
  $: commandPaletteCategories = commandPaletteOpen ? buildCommandPaletteCategories(commandPaletteItems) : []
  $: if (commandPaletteIndex >= filteredCommandPaletteItems.length) {
    commandPaletteIndex = Math.max(0, filteredCommandPaletteItems.length - 1)
  }
  $: commandPaletteVirtualWindow = virtualWindow({
    total: filteredCommandPaletteItems.length,
    itemHeight: COMMAND_PALETTE_ITEM_HEIGHT,
    viewportHeight: commandPaletteResultsHeight,
    scrollTop: commandPaletteScrollTop,
    overscan: COMMAND_PALETTE_OVERSCAN,
    fallbackHeight: 420
  })
  $: commandPaletteVisibleStartIndex = commandPaletteVirtualWindow.start
  $: commandPaletteVisibleEndIndex = commandPaletteVirtualWindow.end
  $: commandPaletteVisibleItems = filteredCommandPaletteItems.slice(commandPaletteVisibleStartIndex, commandPaletteVisibleEndIndex)
  $: commandPaletteVirtualHeight = commandPaletteVirtualWindow.totalHeight
  $: commandPaletteVisibleOffset = commandPaletteVirtualWindow.offset
  $: referenceKeyOptions = referenceKeyOpen
    ? fuzzyFilter(
      referenceCompletionSearchItems,
      referenceKeyInput,
      120
    )
    : []
  $: clampReferenceKeyIndex(referenceKeyOptions.length)
  $: activeFormatGroup = formatGroups.find((group) => group.id === activeFormatGroupId)
  $: activeSourceRefQuery = activeFormatGroup?.sourceRef ?? newSourceRef
  $: filteredSourceRefs = creatingKey && sourceRefOpen ? filterSourceRefs(completionItems, activeSourceRefQuery) : []
  $: groupedSourceRefOptions = filteredSourceRefs.filter((item) => {
    if (item.kind === 'reference') return true
    if (item.kind !== 'alias') return false
    return !!parseSingleCsvReference(item.value)
  })
  $: sourceRefOptions = creatingKey
    ? formatGroups.length && !useManualOverride
      ? groupedSourceRefOptions
      : [
      { kind: 'source-string', label: 'Source string', value: 'Use the text area below' },
      ...filteredSourceRefs
      ]
    : []
  $: clampSourceRefIndex(sourceRefOptions.length)
  $: selectedSourceRow = newSourceTable && newSourceKey ? newSourceRows.find((row) => row.key === newSourceKey.trim()) : null
  $: selectedSourceValue = newSourceValue || selectedSourceRow?.source || selectedSourceRow?.target || ''
  $: sourcePreviewValue = useManualOverride ? '' : selectedSourceValue || newValue || ''
  $: sourcePreviewParts = productionTextParts(sourcePreviewValue || 'Choose table#key, json, or type a source string manually below.')
  $: newArgTemplate = (useManualOverride ? newValue : selectedSourceValue) || newValue
  $: newArgNames = formatArgumentNames(newArgTemplate)
  $: syncNewArgValues(newArgNames)
  $: newBuiltFormat = (
    isFormatTable,
    newValue,
    newSourceRef,
    useManualOverride,
    composerMode,
    newArgNames,
    newArgValues,
    formatGroups,
    buildNewFormatValue()
  )
  $: composerPreviewValue = (
    isFormatTable,
    newValue,
    newSourceRef,
    useManualOverride,
    composerMode,
    newArgNames,
    newArgValues,
    formatGroups,
    valueToCreate()
  )
  $: refreshComposerPreview(composerPreviewValue, selectedTable, activeComposerRenderLanguage, workspace, creatingKey)
  $: refreshArgPreviews(newArgNames, newArgValues, selectedTable, activeComposerRenderLanguage, workspace, creatingKey)
  $: refreshFormatGroupArgPreviews(formatGroups, selectedTable, activeComposerRenderLanguage, workspace, creatingKey)
  $: newPreviewParts = productionTextParts(composerRenderedText || '-')
  $: newIssueReport = (composerPreviewValue, newArgValues, formatGroups, buildNewIssueReport())
  $: createTableOptions = createTablePickerOpen ? (tables, canEditStructure, createTableQuery, filteredCreateTargetTables(createTableQuery)) : []
  $: clampCreateTableIndex(createTableOptions.length)
  $: activeInputLayer = aiOperation
    ? 'aiOperation'
    : externalCsvDecisionOpen
      ? 'externalCsvDecision'
      : refreshConfirmationOpen
        ? 'refreshConfirmation'
        : starterWorkspaceOpen
          ? 'starterWorkspace'
          : newTableDialogOpen
            ? 'newTable'
            : contextMenu
              ? 'contextMenu'
              : commandPaletteOpen
                ? 'commandPalette'
                : quickFixModalOpen
                  ? 'quickFix'
                  : publishModalOpen
                    ? 'publish'
                    : aliasExpandOpen
                      ? 'aliasExpand'
                      : createTablePickerOpen
                        ? 'createTablePicker'
                        : sourceRefOpen
                          ? 'sourceRef'
                          : referenceKeyOpen
                            ? 'referenceKey'
                            : editorContextOpen
                              ? 'editorContext'
                              : creatingKey
                                ? 'composer'
                                : 'app'
  $: rowStyleUsages = collectStyleUsages(
    [selectedRow?.values?.[sourceLanguage], draftValue, preview?.output_value].filter(Boolean).join('\n')
  )
  $: sourceHasReferences = hasSourceReferences(draftValue)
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

  function workspaceName(path = workspace) {
    const name = (path || '').split(/[\\/]/).filter(Boolean).pop() || 'Workspace'
    return name.charAt(0).toLocaleUpperCase() + name.slice(1)
  }

  function workspacePathWithoutCanonicalPrefix(path = '') {
    const value = String(path)
    if (/^\\\\\?\\UNC\\/i.test(value)) return `\\\\${value.slice(8)}`
    return value.replace(/^\\\\\?\\/, '')
  }

  function normalizedWorkspacePath(path = '') {
    return workspacePathWithoutCanonicalPrefix(path)
      .replaceAll('\\', '/')
      .replace(/\/+$/, '')
      .toLocaleLowerCase()
  }

  function sanitizeRecentWorkspaces(items = []) {
    const seen = new Set()
    const sanitized = []
    for (const item of Array.isArray(items) ? items : []) {
      if (typeof item !== 'string') continue
      const path = workspacePathWithoutCanonicalPrefix(item)
      const key = normalizedWorkspacePath(path)
      if (!key || seen.has(key)) continue
      seen.add(key)
      sanitized.push(path)
      if (sanitized.length >= maxRecentWorkspaces) break
    }
    return sanitized
  }

  function otherRecentWorkspaces(items = [], currentPath = '') {
    const current = normalizedWorkspacePath(currentPath)
    const seen = new Set()
    return items.filter((path) => {
      const key = normalizedWorkspacePath(path)
      if (!key || key === current || seen.has(key)) return false
      seen.add(key)
      return true
    })
  }

  function editorNavLabel() {
    return 'Translation'
  }

  function workspaceRoleLabel() {
    return role === 'translator' ? 'Translator workspace' : 'Developer workspace'
  }

  function toggleTheme() {
    const index = themeOptions.findIndex((item) => item.id === theme)
    theme = themeOptions[(index + 1) % themeOptions.length].id
  }

  function readRecentWorkspaces() {
    if (typeof localStorage === 'undefined') return []
    try {
      const value = JSON.parse(localStorage.getItem(recentWorkspacesKey) || '[]')
      const sanitized = sanitizeRecentWorkspaces(value)
      if (JSON.stringify(value) !== JSON.stringify(sanitized)) {
        localStorage.setItem(recentWorkspacesKey, JSON.stringify(sanitized))
      }
      return sanitized
    } catch {
      return []
    }
  }

  function readRecentCommands() {
    if (typeof localStorage === 'undefined') return []
    try {
      const value = JSON.parse(localStorage.getItem(recentCommandPaletteKey) || '[]')
      return Array.isArray(value) ? value.filter((item) => typeof item === 'string') : []
    } catch {
      return []
    }
  }

  async function loadReferenceAliases(path = workspace) {
    if (!path) {
      referenceAliases = []
      referenceAliasDirty = false
      return
    }
    try {
      const aliases = await invoke('reference_aliases', { path })
      referenceAliases = (aliases || []).map(normalizedReferenceAlias).filter((item) => item.shortcut && item.value)
      referenceAliasDirty = false
    } catch (error) {
      referenceAliases = []
      referenceAliasDirty = false
      log = String(error)
    }
  }

  async function saveReferenceAliases() {
    if (!workspace || !workspaceMutationAvailable()) return
    await run(async () => {
      const aliases = referenceAliases.map(persistedReferenceAlias)
      const backup = await invoke('save_reference_aliases', { path: workspace, aliases })
      referenceAliases = aliases.filter((item) => item.shortcut && item.value)
      referenceAliasDirty = false
      await refreshUndoState()
      log = `Saved ${referenceAliases.length} reference alias${referenceAliases.length === 1 ? '' : 'es'}. Backup: ${backup}`
    })
  }

  function normalizedReferenceAlias(alias = {}) {
    return {
      shortcut: normalizeAliasShortcut(alias.shortcut),
      value: String(alias.value || '').trim(),
      note: String(alias.note || '').trim()
    }
  }

  function persistedReferenceAlias(alias = {}) {
    const normalized = normalizedReferenceAlias(alias)
    return { ...normalized, value: normalizeAliasValue(normalized.value) }
  }

  function normalizeAliasShortcut(value) {
    return String(value || '')
      .trim()
      .replace(/^@+/, '')
      .replace(/\s+/g, '-')
      .replace(/[^A-Za-z0-9_.-]/g, '')
  }

  function normalizeAliasValue(value) {
    const text = String(value || '').trim()
    const source = parseSourceRef(text)
    if (source.table && source.key && !/^[\[{<]/.test(text)) return `[${source.table}#${source.key}]`
    return text
  }

  function buildReferenceAliasLookup(aliases) {
    const lookup = new Map()
    for (const alias of aliases || []) {
      const normalized = normalizedReferenceAlias(alias)
      const value = normalizeAliasValue(normalized.value)
      if (normalized.shortcut && value) lookup.set(normalized.shortcut.toLowerCase(), { ...normalized, value })
    }
    return lookup
  }

  function filterReferenceAliases(aliases, queryText) {
    const items = (aliases || []).map((alias, index) => ({
      item: { ...alias, index },
      search: `${alias.shortcut || ''} ${alias.value || ''} ${alias.note || ''}`.toLowerCase()
    }))
    return fuzzyFilter(items, queryText, 200)
  }

  function filterAliasExpandOptions(index, queryText, remoteEntries, completionEntries, localEntries) {
    if (index < 0) return []
    if (!referenceAliases[index]) return []
    const entries = mergeSearchEntries([
      remoteEntries,
      completionEntries,
      localEntries
    ])
    return fuzzyFilter(entries, queryText || '', 80)
  }

  function mergeSearchEntries(lists) {
    const merged = new Map()
    for (const list of lists || []) {
      for (const entry of list || []) {
        const item = entry.item || entry
        const key = `${item.kind}:${item.label}`
        if (!merged.has(key)) merged.set(key, entry)
      }
    }
    return [...merged.values()]
  }

  function buildAliasExpandLocalSearchItems(currentRows, tableKey) {
    if (!tableKey || !Array.isArray(currentRows) || !currentRows.length) return []
    return currentRows
      .filter((row) => row?.key)
      .map((row) => {
        const label = `${tableKey}#${row.key}`
        const item = {
          kind: 'reference',
          label,
          value: `[${label}]`,
          preview: row.source || row.target || ''
        }
        return {
          item,
          search: `${item.kind} ${item.label} ${item.value} ${item.preview}`.toLowerCase()
        }
      })
  }

  function clampAliasExpandIndex(length) {
    if (length <= 0) {
      aliasExpandIndex = 0
    } else if (aliasExpandIndex >= length) {
      aliasExpandIndex = length - 1
    } else if (aliasExpandIndex < 0) {
      aliasExpandIndex = 0
    }
  }

  function openAliasExpandPicker(index) {
    aliasExpandEditingIndex = index
    aliasExpandIndex = 0
    aliasExpandOpen = true
    scheduleAliasExpandOptions(index, 0)
  }

  function closeAliasExpandPicker() {
    aliasExpandOpen = false
    aliasExpandEditingIndex = -1
    aliasExpandIndex = 0
    aliasExpandLoading = false
    aliasExpandRequestToken += 1
    if (aliasExpandTimer) {
      clearTimeout(aliasExpandTimer)
      aliasExpandTimer = null
    }
  }

  function scheduleAliasExpandOptions(index, delay = 100) {
    if (aliasExpandTimer) clearTimeout(aliasExpandTimer)
    aliasExpandTimer = setTimeout(() => {
      aliasExpandTimer = null
      void loadAliasExpandOptions(index)
    }, delay)
  }

  function aliasExpandBackendQuery(value) {
    const text = String(value || '').trim().replace(/^\[/, '').replace(/\]$/, '')
    if (/^(?:json|j)\.[^\s]+$/i.test(text) || /^[A-Za-z0-9_.-]+#[^\s]+$/i.test(text)) return text
    const terms = searchTerms(text)
    if (!terms.length) return ''
    return terms.sort((left, right) => right.length - left.length)[0]
  }

  async function loadAliasExpandOptions(index) {
    if (!workspace || index < 0) {
      aliasExpandRemoteItems = []
      aliasExpandLoading = false
      return
    }
    const alias = referenceAliases[index]
    const query = aliasExpandBackendQuery(alias?.value || '')
    const token = ++aliasExpandRequestToken
    aliasExpandLoading = true
    try {
      const items = await invoke('completion_items', {
        path: workspace,
        query,
        limit: 160
      })
      if (token !== aliasExpandRequestToken) return
      aliasExpandRemoteItems = (items || []).filter((item) => item.kind === 'reference' || item.kind === 'json')
      aliasExpandIndex = 0
    } catch (error) {
      if (token === aliasExpandRequestToken) log = String(error)
    } finally {
      if (token === aliasExpandRequestToken) aliasExpandLoading = false
    }
  }

  function chooseAliasExpandOption(index, option) {
    if (!option) return
    updateReferenceAlias(index, { value: option.value })
    closeAliasExpandPicker()
  }

  function handleAliasExpandKeydown(event, index) {
    if (!aliasExpandOpen || aliasExpandEditingIndex !== index) return
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      aliasExpandIndex = Math.min(aliasExpandIndex + 1, aliasExpandOptions.length - 1)
      keepActiveOptionVisible(event.currentTarget, aliasExpandIndex)
    } else if (event.key === 'ArrowUp') {
      event.preventDefault()
      aliasExpandIndex = Math.max(aliasExpandIndex - 1, 0)
      keepActiveOptionVisible(event.currentTarget, aliasExpandIndex)
    } else if (event.key === 'Enter') {
      event.preventDefault()
      chooseAliasExpandOption(index, aliasExpandOptions[aliasExpandIndex])
    } else if (event.key === 'Escape') {
      event.preventDefault()
      closeAliasExpandPicker()
    }
  }

  function handleAliasExpandFocusout(event, index) {
    if (!aliasExpandOpen || aliasExpandEditingIndex !== index) return
    if (event.currentTarget.contains(event.relatedTarget)) return
    closeAliasExpandPicker()
  }

  function defaultAliasValue() {
    if (selectedTable && selectedRow?.key) return `[${selectedTable}#${selectedRow.key}]`
    if (referenceFocus?.table && referenceFocus?.key) return `[${referenceFocus.table}#${referenceFocus.key}]`
    return ''
  }

  function addReferenceAlias() {
    const value = defaultAliasValue()
    appendReferenceAlias(value)
  }

  function appendReferenceAlias(value = defaultAliasValue(), preferredShortcut = '') {
    const base = value ? value.replace(/^\[/, '').replace(/\]$/, '').replace('#', '.') : 'alias'
    let shortcut = normalizeAliasShortcut(preferredShortcut || base.split('.').filter(Boolean).slice(-2).join('_') || 'alias')
    const existing = new Set(referenceAliases.map((alias) => alias.shortcut.toLowerCase()))
    let index = 2
    const root = shortcut
    while (existing.has(shortcut.toLowerCase())) {
      shortcut = `${root}_${index}`
      index += 1
    }
    referenceAliases = [...referenceAliases, { shortcut, value, note: '' }]
    referenceAliasDirty = true
    return shortcut
  }

  function updateReferenceAlias(index, patch) {
    const next = [...referenceAliases]
    const current = next[index] || { shortcut: '', value: '', note: '' }
    next[index] = normalizedReferenceAlias({ ...current, ...patch })
    referenceAliases = next
    referenceAliasDirty = true
    if (aliasExpandOpen && aliasExpandEditingIndex === index && Object.prototype.hasOwnProperty.call(patch, 'value')) {
      scheduleAliasExpandOptions(index)
    }
  }

  function deleteReferenceAlias(index) {
    referenceAliases = referenceAliases.filter((_, itemIndex) => itemIndex !== index)
    referenceAliasDirty = true
  }

  async function handleReferenceAliasKeydown(event, setValue, afterExpand = null) {
    const expand = referenceAliasExpandRequest(event)
    if (!expand) return
    const match = referenceAliasAtCursor(event.currentTarget)
    if (!match) return
    event.preventDefault()
    event.stopPropagation()
    await expandReferenceAliasAtCursor(event.currentTarget, setValue, afterExpand, expand.appendText, match)
  }

  async function handleGenericReferenceAliasShortcut(event) {
    const expand = referenceAliasExpandRequest(event)
    if (!expand || !eventTargetAllowsAliasExpansion(event.target)) return false
    const match = referenceAliasAtCursor(event.target)
    if (!match) return false
    event.preventDefault()
    event.stopPropagation()
    await expandReferenceAliasInTextField(event.target, expand.appendText, match)
    return true
  }

  function referenceAliasExpandRequest(event) {
    if (event.key === 'Tab') return { appendText: '' }
    if ((event.key === ' ' || event.key === 'Spacebar') && !event.ctrlKey && !event.metaKey && !event.altKey) {
      return { appendText: ' ' }
    }
    return null
  }

  function eventTargetAllowsAliasExpansion(target) {
    const tag = target?.tagName?.toLowerCase()
    if (tag === 'textarea') return true
    if (tag !== 'input') return false
    const type = (target.getAttribute('type') || 'text').toLowerCase()
    return !['button', 'checkbox', 'color', 'file', 'hidden', 'image', 'radio', 'range', 'reset', 'submit'].includes(type)
  }

  function referenceAliasAtCursor(target) {
    if (!target || !referenceAliasLookup.size) return false
    const text = target.value || ''
    const start = target.selectionStart ?? text.length
    const end = target.selectionEnd ?? start
    const prefix = text.slice(0, start)
    const match = prefix.match(/(?:^|[\s([{:,])(@[A-Za-z0-9_.-]+)$/)
    const token = match?.[1] || ''
    if (!token) return false
    const alias = referenceAliasLookup.get(token.slice(1).toLowerCase())
    if (!alias?.value) return false
    const tokenStart = start - token.length
    return { text, start, end, alias, tokenStart }
  }

  async function expandReferenceAliasInTextField(target, appendText = '', match = referenceAliasAtCursor(target)) {
    if (!target || !match) return false
    const { text, end, alias, tokenStart } = match
    const replacement = `${alias.value}${appendText}`
    const nextValue = `${text.slice(0, tokenStart)}${replacement}${text.slice(end)}`
    const nextPosition = tokenStart + replacement.length
    target.value = nextValue
    target.dispatchEvent(new Event('input', { bubbles: true }))
    await tick()
    target.focus()
    target.setSelectionRange?.(nextPosition, nextPosition)
    return true
  }

  async function expandReferenceAliasAtCursor(target, setValue, afterExpand = null, appendText = '', match = referenceAliasAtCursor(target)) {
    if (!target || !match) return false
    const { text, end, alias, tokenStart } = match
    const replacement = `${alias.value}${appendText}`
    const nextValue = `${text.slice(0, tokenStart)}${replacement}${text.slice(end)}`
    const nextPosition = tokenStart + replacement.length
    await setValue(nextValue)
    if (afterExpand) await afterExpand(nextValue)
    await tick()
    target.focus()
    target.setSelectionRange?.(nextPosition, nextPosition)
    return true
  }

  function rememberWorkspace(pathToRemember) {
    if (!pathToRemember || typeof pathToRemember !== 'string') return
    recentWorkspaces = sanitizeRecentWorkspaces([
      workspacePathWithoutCanonicalPrefix(pathToRemember),
      ...recentWorkspaces
    ])
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem(recentWorkspacesKey, JSON.stringify(recentWorkspaces))
    }
  }

  function forgetRecentWorkspace(pathToForget) {
    const forgottenKey = normalizedWorkspacePath(pathToForget)
    recentWorkspaces = recentWorkspaces.filter((item) => normalizedWorkspacePath(item) !== forgottenKey)
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem(recentWorkspacesKey, JSON.stringify(recentWorkspaces))
    }
  }

  function notificationKindForMessage(message) {
    const value = String(message || '').toLowerCase()
    if (/error|failed|invalid|cannot|missing|not found|empty|blocked/.test(value)) return 'error'
    if (/warning|stale|issue|skipped/.test(value)) return 'warning'
    return 'info'
  }

  function pushNotification(message, kind = 'info') {
    const text = String(message || '').trim()
    if (!text) return
    const id = nextNotificationId
    nextNotificationId += 1
    notifications = [{ id, kind, message: text }, ...notifications].slice(0, 5)
    window.setTimeout(() => removeNotification(id), kind === 'error' ? 9000 : 5200)
  }

  function removeNotification(id) {
    notifications = notifications.filter((item) => item.id !== id)
  }

  async function confirmGitignoreNotice() {
    const notice = gitignoreNotice
    if (!notice || gitignoreNoticeSaving) return
    if (notice.reason !== 'missing_file') {
      gitignoreNotice = null
      return
    }

    gitignoreNoticeSaving = true
    try {
      const createdPath = await invoke('create_workspace_gitignore', { path: workspace })
      gitignoreNotice = null
      log = `Added ${workspacePathWithoutCanonicalPrefix(createdPath)}.`
    } catch (error) {
      log = String(error).replace(/^Error:\s*/i, '')
      lastNotifiedLog = log
      pushNotification(log, 'error')
    } finally {
      gitignoreNoticeSaving = false
    }
  }

  async function run(action) {
    busy = true
    try {
      await action()
    } catch (error) {
      log = String(error)
      lastNotifiedLog = log
      pushNotification(log, 'error')
    } finally {
      busy = false
    }
  }

  function workspaceMutationAvailable() {
    if (!workspaceWritesLocked) return true
    log = `Close ${externalCsvEdit?.file_name || 'the external CSV'} and reload it before changing this workspace.`
    return false
  }

  async function runAi(title, detail, action) {
    if (aiOperation) return
    aiOperation = {
      title,
      detail,
      model: effectiveAiModel(),
      provider: appSettings.ai_provider === 'chatgpt_subscription' ? 'ChatGPT subscription' : 'OpenAI API'
    }
    await tick()
    aiOperationDialog?.focus()
    try {
      await run(action)
    } finally {
      aiOperation = null
    }
  }

  async function refreshUndoState() {
    if (!workspace) {
      undoState = { can_undo: false, can_redo: false, undo: null, redo: null }
      undoHistoryItems = []
      return
    }
    try {
      undoState = await invoke('undo_status', { path: workspace })
      const result = await invoke('undo_history', { path: workspace, limit: 200 })
      undoHistoryItems = result?.items || []
    } catch (error) {
      log = String(error)
    }
  }

  async function performUndoRedo(action) {
    if (!workspace || !workspaceMutationAvailable()) return
    const command = action === 'redo' ? 'redo_last' : 'undo_last'
    await run(async () => {
      const result = await invoke(command, { path: workspace })
      await refreshWorkspaceAfterUndoRedo()
      undoState = result.status || undoState
      const label = result.transaction?.label || 'change'
      log = `${action === 'redo' ? 'Redid' : 'Undid'} ${label}.`
    })
  }

  async function refreshWorkspaceAfterUndoRedo() {
    const refreshed = await invoke('open_workspace', { path: workspace })
    await applyRefreshedWorkspace(refreshed)
  }

  async function applyRefreshedWorkspace(refreshed) {
    const previousTable = selectedTable
    const previousKey = selectedRow?.key
    invalidateCompletionItems()
    jsonFilesLoaded = false
    jsonFilesLoading = null
    syntaxPartsCache.clear()
    productionTextPartsCache.clear()
    state = refreshed
    savedStyles = deepClone(refreshed.styles || {})
    tables = state.tables.filter((table) => !table.is_resource)
    if (previousTable && tables.some((table) => table.key === previousTable)) {
      selectedTable = previousTable
    } else {
      selectedTable = selectableTablesForTab(tab).find(Boolean)?.key || tables[0]?.key || ''
    }
    const active = tables.find((table) => table.key === selectedTable)
    selectedLanguage = active?.languages?.includes(selectedLanguage) ? selectedLanguage : tableDefaultLanguage(active)
    renderLanguage = active?.languages?.includes(renderLanguage) ? renderLanguage : selectedLanguage
    styleDirty = false
    styleVersion += 1
    await loadReferenceAliases()
    if (selectedTable) {
      await loadRows({ keepSelection: true })
      if (previousKey && !selectedRow && rows.some((row) => row.key === previousKey)) {
        await chooseRow({ key: previousKey }, { record: false })
      }
    }
    if (tab === 'json') await loadJsonFiles()
    if (tab === 'settings' && (settingsCategory === 'glossary' || settingsCategory === 'context')) await loadAiKnowledge()
    if (tab === 'changes') await refreshChanges({ record: false })
    else await refreshUndoState()
  }

  function applyChangesSummary(summary) {
    changesSummary = summary
    staleState = {
      initialized: !!summary?.history_initialized,
      stale: summary?.stale_cells || [],
      missing: summary?.missing_cells || [],
      up_to_date: 0
    }
    releases = summary?.releases || []
  }

  async function refreshExternalCsvDependentState() {
    const [summary, drafts] = await Promise.all([
      invoke('changes_summary', {
        path: workspace,
        selectedRelease: selectedRelease || null
      }),
      invoke('ai_drafts', { path: workspace })
    ])
    applyChangesSummary(summary)
    aiDrafts = drafts.drafts || []
    activeAiDraft = null
  }

  async function withUndoGroup(label, origin, action) {
    if (!workspaceMutationAvailable()) return
    if (!workspace) return action()
    let groupStarted = false
    try {
      await invoke('undo_begin_group', { path: workspace, label, origin })
      groupStarted = true
      const result = await action()
      await invoke('undo_end_group', { path: workspace })
      await refreshUndoState()
      return result
    } catch (error) {
      if (groupStarted) {
        try {
          await invoke('undo_end_group', { path: workspace })
          await refreshUndoState()
        } catch (_groupError) {
          try {
            await invoke('undo_cancel_group', { path: workspace })
          } catch (_cancelError) {
            // Best effort: the original error is more useful to show.
          }
        }
      }
      throw error
    }
  }

  function undoSummaryLabel(transaction) {
    if (!transaction) return ''
    const count = transaction.change_count || transaction.affected?.length || 0
    return count > 1 ? `${transaction.label} (${count})` : transaction.label
  }

  function resetWorkspaceLazyData() {
    completionItemsVersion += 1
    completionItems = []
    localCompletionItems = []
    completionItemsLoaded = false
    completionItemsLoading = null
    spriteEntries = []
    spriteEntriesLoaded = false
    spriteEntriesLoading = null
    spriteCatalogVersion += 1
    jsonFiles = []
    jsonFilesLoaded = false
    jsonFilesLoading = null
    selectedJsonKey = ''
    jsonTextDraft = ''
    selectedSpriteName = ''
    savedStyles = {}
    styleSearch = ''
    selectedStyleName = ''
    creatingStyle = false
    newStyleName = ''
    referenceAliases = []
    referenceAliasDirty = false
    aliasSearch = ''
    aliasExpandOpen = false
    aliasExpandEditingIndex = -1
    aliasExpandRemoteItems = []
    aliasExpandLoading = false
    aliasExpandRequestToken += 1
    if (aliasExpandTimer) {
      clearTimeout(aliasExpandTimer)
      aliasExpandTimer = null
    }
    undoState = { can_undo: false, can_redo: false, undo: null, redo: null }
    undoHistoryItems = []
    stringRowFilter = 'all'
    syntaxPartsCache.clear()
    productionTextPartsCache.clear()
  }

  function invalidateCompletionItems() {
    completionItemsVersion += 1
    completionItems = []
    completionItemsLoaded = false
    completionItemsLoading = null
  }

  async function activateWorkspace(requestedPath, initialSelection = {}) {
    const openedState = await invoke('open_workspace', { path: requestedPath })
    gitignoreNoticeSaving = false
    gitignoreNotice = openedState.gitignore_warning || null
    workspace = openedState.path || requestedPath
    externalCsvEdit = await invoke('get_external_csv_edit', { path: workspace })
    externalCsvEditError = ''
    resetWorkspaceLazyData()
    state = openedState
    savedStyles = deepClone(openedState.styles || {})
    styleDirty = false
    styleVersion += 1
    tables = state.tables.filter((table) => !table.is_resource)
    const requestedTable = initialSelection.table
      ? tables.find((table) => table.key === initialSelection.table)
      : null
    const firstTable = requestedTable || selectableTablesForTab(tab).find(Boolean) || selectableTablesForTab('editor')[0] || tables[0]
    selectedTable = firstTable?.key || ''
    selectedLanguage = initialSelection.language && firstTable?.languages?.includes(initialSelection.language)
      ? initialSelection.language
      : tableDefaultLanguage(firstTable) || state.source_language || ''
    renderLanguage = selectedLanguage || state.source_language || ''
    await loadRows({ selectionKey: initialSelection.key || '' })
    await loadAppSettings()
    await loadAiKnowledge()
    await loadReferenceAliases()
    await refreshUndoState()
    void ensureSpriteCatalog()
    void refreshValidationBadge(workspace)
    rememberWorkspace(workspace)
    if (tab === 'home') await switchTab('editor')
    log = `Opened ${workspacePathWithoutCanonicalPrefix(workspace)}`
  }

  async function openWorkspace(pathToOpen = workspace) {
    const requestedPath = typeof pathToOpen === 'string' ? pathToOpen : workspace
    if (!requestedPath) {
      log = 'Choose a workspace folder first.'
      return
    }
    if (workspaceWritesLocked && normalizedWorkspacePath(requestedPath) !== normalizedWorkspacePath(workspace)) {
      log = 'Close the external CSV and reload it before switching workspaces.'
      return
    }
    await run(() => activateWorkspace(requestedPath))
  }

  function refreshDirtyState() {
    return {
      rowDirty: selectedRowDirty,
      workflowDirty,
      jsonDirty,
      styleDirty,
      appSettingsDirty,
      glossaryDirty,
      gameContextDirty,
      referenceAliasDirty
    }
  }

  function refreshDraftDescription(drafts) {
    if (drafts.length === 1) return drafts[0]
    if (drafts.length === 2) return drafts.join(' and ')
    return `${drafts.slice(0, -1).join(', ')}, and ${drafts.at(-1)}`
  }

  async function requestContextualRefresh(event) {
    if (!workspace || busy || workspaceWritesLocked) return
    refreshTrigger = event?.currentTarget || document.activeElement
    const target = {
      ...refreshTarget,
      targetLanguage: selectedLanguage
    }
    const drafts = affectedRefreshDrafts(target.scope, refreshDirtyState())
    if (drafts.length) {
      pendingRefreshTarget = target
      pendingRefreshDrafts = drafts
      refreshConfirmationOpen = true
      await tick()
      refreshConfirmationDialog?.focus()
      return
    }
    await performContextualRefresh(target)
  }

  async function closeRefreshConfirmation({ restoreFocus = true } = {}) {
    if (refreshing) return
    refreshConfirmationOpen = false
    pendingRefreshTarget = null
    pendingRefreshDrafts = []
    await tick()
    if (restoreFocus) refreshTrigger?.focus()
  }

  function handleRefreshConfirmationKeydown(event) {
    if (event.key !== 'Tab' || !refreshConfirmationDialog) return
    const focusable = [...refreshConfirmationDialog.querySelectorAll('button:not([disabled])')]
      .filter((element) => element.offsetParent !== null)
    if (!focusable.length) return
    const first = focusable[0]
    const last = focusable[focusable.length - 1]
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault()
      last.focus()
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault()
      first.focus()
    }
  }

  async function confirmContextualRefresh() {
    const target = pendingRefreshTarget
    if (!target) return
    refreshConfirmationOpen = false
    pendingRefreshTarget = null
    pendingRefreshDrafts = []
    await performContextualRefresh(target)
  }

  async function performContextualRefresh(target) {
    if (!target || refreshing) return
    refreshing = true
    await run(async () => {
      if (target.scope === 'table') {
        await refreshCurrentTable(target)
      } else {
        await refreshCurrentWorkspace()
      }
    })
    refreshing = false
    await tick()
    refreshTrigger?.focus()
  }

  async function refreshCurrentTable(target) {
    const previousKey = selectedRow?.key || ''
    const nextRows = await invoke('refresh_table', {
      path: workspace,
      table: target.table,
      targetLanguage: target.targetLanguage || null
    })
    if (selectedTable !== target.table) return
    rows = nextRows
    rowsTable = target.table
    reconcileStringRowSelection(nextRows)
    invalidateCompletionItems()
    const refreshedSelection = previousKey ? nextRows.find((row) => row.key === previousKey) : null
    if (refreshedSelection) {
      await chooseRow(refreshedSelection, { record: false })
    } else {
      clearStringRowInspection()
    }
    await refreshUndoState()
    log = `Refreshed ${target.table}.`
    await refreshValidationBadge(workspace)
  }

  async function refreshCurrentWorkspace() {
    const previousSprite = selectedSpriteName
    const previousStyle = selectedStyleName
    const previousJsonKey = selectedJsonKey
    const refreshed = await invoke('refresh_workspace', { path: workspace })
    spriteEntries = []
    spriteEntriesLoaded = false
    spriteEntriesLoading = null
    spriteCatalogVersion += 1
    await applyRefreshedWorkspace(refreshed)
    await loadAppSettings({ refreshProvider: false })
    await loadAiKnowledge()
    if (tab === 'sprites') {
      await ensureSpriteCatalog()
      selectedSpriteName = refreshedSelection(previousSprite, spriteEntries.map((sprite) => sprite.name))
    }
    if (tab === 'styles') {
      selectedStyleName = refreshedSelection(previousStyle, Object.keys(state?.styles || {}))
    }
    if (tab === 'json' && previousJsonKey && !jsonFiles.some((file) => file.key === previousJsonKey)) {
      if (jsonFiles.length) selectJsonFile(jsonFiles[0])
      else {
        selectedJsonKey = ''
        jsonDraft = null
        jsonTextDraft = ''
      }
    }
    log = 'Refreshed workspace.'
    await refreshValidationBadge(workspace)
  }

  async function chooseWorkspace() {
    if (workspaceWritesLocked) {
      log = 'Close the external CSV and reload it before switching workspaces.'
      return
    }
    const selected = await open({
      directory: true,
      multiple: false,
      title: 'Choose Lokate workspace folder'
    })
    if (typeof selected === 'string') {
      await openWorkspace(selected)
    }
  }

  async function openStarterWorkspaceDialog(event) {
    starterWorkspaceTrigger = event?.currentTarget || document.activeElement
    starterWorkspaceName = 'pocket-garden-localization'
    starterWorkspaceParent = ''
    starterWorkspaceError = ''
    starterWorkspaceOpen = true
    await tick()
    starterWorkspaceNameInput?.focus()
    starterWorkspaceNameInput?.select()
  }

  async function closeStarterWorkspaceDialog() {
    if (starterWorkspaceCreating) return
    starterWorkspaceOpen = false
    starterWorkspaceError = ''
    await tick()
    starterWorkspaceTrigger?.focus()
  }

  async function revealStarterWorkspaceError() {
    await tick()
    starterWorkspaceDialog?.querySelector('.starter-workspace-error')?.scrollIntoView({ block: 'nearest' })
  }

  async function chooseStarterWorkspaceParent() {
    try {
      const selected = await open({
        directory: true,
        multiple: false,
        title: 'Choose parent folder for the new workspace'
      })
      if (typeof selected === 'string') {
        starterWorkspaceParent = selected
        starterWorkspaceError = ''
      }
    } catch (error) {
      starterWorkspaceError = `Could not open the folder chooser: ${String(error).replace(/^Error:\s*/i, '')}`
      log = starterWorkspaceError
      lastNotifiedLog = log
      await revealStarterWorkspaceError()
    }
  }

  async function createStarterWorkspace() {
    const name = starterWorkspaceName.trim()
    if (!name) {
      starterWorkspaceError = 'Enter a workspace name.'
      starterWorkspaceNameInput?.focus()
      return
    }
    if (!starterWorkspaceParent) {
      starterWorkspaceError = 'Choose the parent folder where Lokate should create the workspace.'
      return
    }

    starterWorkspaceCreating = true
    starterWorkspaceError = ''
    let createdPath = ''
    try {
      const result = await invoke('create_starter_workspace', {
        parent: starterWorkspaceParent,
        name
      })
      createdPath = result.path
      await activateWorkspace(createdPath, {
        table: 'basics',
        language: 'Vietnamese (Vietnam)(vi-VN)',
        key: 'ready_to_grow'
      })
      starterWorkspaceOpen = false
      log = 'Starter workspace created. Translate this empty Vietnamese value, then run validation.'
    } catch (error) {
      const detail = String(error).replace(/^Error:\s*/i, '')
      starterWorkspaceError = createdPath
        ? `The workspace was created at ${createdPath}, but Lokate could not open it: ${detail}`
        : detail
      log = starterWorkspaceError
      lastNotifiedLog = log
      await revealStarterWorkspaceError()
    } finally {
      starterWorkspaceCreating = false
    }
  }

  function handleStarterWorkspaceKeydown(event) {
    if (event.key !== 'Tab' || !starterWorkspaceDialog) return
    const focusable = [...starterWorkspaceDialog.querySelectorAll('button:not([disabled]), input:not([disabled])')]
      .filter((element) => element.offsetParent !== null)
    if (!focusable.length) return
    const first = focusable[0]
    const last = focusable[focusable.length - 1]
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault()
      last.focus()
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault()
      first.focus()
    }
  }

  function newTablePathStem(value = newTableKey) {
    return value
      .trim()
      .replace(/[\\/:*?"<>|]+/g, '-')
      .replace(/\s+/g, '-')
      .replace(/^-+|-+$/g, '')
  }

  function refreshNewTablePathSuggestions() {
    const stem = newTablePathStem()
    if (!newTablePathEdited) {
      newTablePath = stem ? `${newTableKind === 'format' ? 'format' : 'translator'}/${stem}.csv` : ''
    }
    if (!newTableOutputEdited) {
      newTableOutput = stem ? `final/${stem}.csv` : ''
    }
  }

  function resetNewTableForm(kind = tab === 'formats' ? 'format' : 'translator') {
    newTableKind = kind
    newTableKey = ''
    newTablePath = ''
    newTableOutputEnabled = false
    newTableOutput = ''
    newTableStyle = ''
    newTableAdvancedOpen = false
    newTableLinkableEnabled = false
    newTableLinkableType = ''
    newTableLinkSourceEnabled = false
    newTableLinkSourceType = ''
    newTablePathEdited = false
    newTableOutputEdited = false
    newTableError = ''
    newTableErrorField = ''
  }

  async function openNewTableDialog(event) {
    if (!workspace || role !== 'developer' || workspaceWritesLocked || busy) return
    newTableTrigger = event?.currentTarget || document.activeElement
    resetNewTableForm()
    newTableDialogOpen = true
    await tick()
    newTableKeyInput?.focus()
  }

  async function closeNewTableDialog({ restoreFocus = true } = {}) {
    if (newTableSubmitting) return
    newTableDialogOpen = false
    newTableError = ''
    newTableErrorField = ''
    await tick()
    if (restoreFocus) newTableTrigger?.focus()
  }

  function selectNewTableKind(kind) {
    if (newTableSubmitting || kind === newTableKind) return
    newTableKind = kind
    refreshNewTablePathSuggestions()
    newTableError = ''
    newTableErrorField = ''
  }

  function handleNewTableKeyInput(event) {
    newTableKey = event.currentTarget.value
    refreshNewTablePathSuggestions()
    newTableError = ''
    newTableErrorField = ''
  }

  function handleNewTablePathInput(event) {
    newTablePathEdited = true
    newTablePath = event.currentTarget.value
    newTableError = ''
    newTableErrorField = ''
  }

  function handleNewTableOutputInput(event) {
    newTableOutputEdited = true
    newTableOutput = event.currentTarget.value
    newTableError = ''
    newTableErrorField = ''
  }

  async function toggleNewTableOutput() {
    if (newTableSubmitting) return
    newTableOutputEnabled = !newTableOutputEnabled
    if (newTableOutputEnabled && !newTableOutput) refreshNewTablePathSuggestions()
    if (newTableErrorField === 'output') {
      newTableError = ''
      newTableErrorField = ''
    }
    if (newTableOutputEnabled) {
      await tick()
      newTableOutputInput?.focus()
    }
  }

  function handleNewTableDialogKeydown(event) {
    if (event.key !== 'Tab' || !newTableDialog) return
    const focusable = [...newTableDialog.querySelectorAll('button:not([disabled]), input:not([disabled]), select:not([disabled]), summary')]
      .filter((element) => element.offsetParent !== null)
    if (!focusable.length) return
    const first = focusable[0]
    const last = focusable[focusable.length - 1]
    if (event.shiftKey && document.activeElement === first) {
      event.preventDefault()
      last.focus()
    } else if (!event.shiftKey && document.activeElement === last) {
      event.preventDefault()
      first.focus()
    }
  }

  async function revealNewTableError() {
    if (['linkableType', 'linkSourceType'].includes(newTableErrorField)) {
      newTableAdvancedOpen = true
    }
    await tick()
    const error = newTableDialog?.querySelector('.new-table-error')
    error?.scrollIntoView({ block: 'nearest' })
    const fields = {
      key: newTableKeyInput,
      path: newTablePathInput,
      output: newTableOutputInput,
      linkableType: newTableLinkableTypeInput,
      linkSourceType: newTableLinkSourceTypeInput
    }
    fields[newTableErrorField]?.focus()
  }

  function validateNewTableForm() {
    if (!newTableKey.trim()) return { field: 'key', message: 'Enter the reference key used to identify this table.' }
    if (!newTablePath.trim()) return { field: 'path', message: 'Enter a workspace-relative CSV path.' }
    if (newTableOutputEnabled && !newTableOutput.trim()) return { field: 'output', message: 'Enter the generated output CSV path or turn off generated output.' }
    if (newTableKind === 'translator' && newTableLinkableEnabled && !newTableLinkableType.trim()) {
      return { field: 'linkableType', message: 'Enter the link target type or turn off normalized link targets.' }
    }
    if (newTableKind === 'format' && newTableLinkSourceEnabled) {
      if (!newTableLinkSourceType.trim()) return { field: 'linkSourceType', message: 'Enter the link source type or turn off normalized link sources.' }
    }
    return null
  }

  async function submitNewTable() {
    const validationError = validateNewTableForm()
    if (validationError) {
      newTableError = validationError.message
      newTableErrorField = validationError.field
      await revealNewTableError()
      return
    }

    newTableSubmitting = true
    newTableError = ''
    newTableErrorField = ''
    let result
    try {
      result = await invoke('create_table', {
        path: workspace,
        table: {
          kind: newTableKind,
          key: newTableKey.trim(),
          path: newTablePath.trim(),
          output: newTableOutputEnabled ? newTableOutput.trim() : '',
          style: newTableStyle,
          linkable: newTableKind === 'translator' && newTableLinkableEnabled
            ? { type: newTableLinkableType.trim() }
            : null,
          linkSource: newTableKind === 'format' && newTableLinkSourceEnabled
            ? { type: newTableLinkSourceType.trim() }
            : null
        }
      })
    } catch (error) {
      newTableSubmitting = false
      newTableError = String(error).replace(/^Error:\s*/i, '')
      newTableErrorField = /key/i.test(newTableError) ? 'key' : /output/i.test(newTableError) ? 'output' : /path|csv/i.test(newTableError) ? 'path' : ''
      log = newTableError
      lastNotifiedLog = log
      await revealNewTableError()
      return
    }

    const destination = result.table.kind === 'format' ? 'formats' : 'editor'
    let activationError = ''
    try {
      gitignoreNotice = result.workspace.gitignore_warning || null
      await applyRefreshedWorkspace(result.workspace)
      await switchTab(destination, { record: false })
      const createdTable = tables.find((table) => table.key.toLocaleLowerCase() === result.table.key.toLocaleLowerCase())
      if (!createdTable) throw new Error(`The table was created, but ${result.table.key} was not available after refresh.`)
      await chooseTable(createdTable, { record: false })
      await startCreateKey()
    } catch (error) {
      activationError = String(error).replace(/^Error:\s*/i, '')
    }

    newTableSubmitting = false
    await closeNewTableDialog({ restoreFocus: false })
    log = activationError
      ? `Created ${result.table.key} at ${result.table.path}, but Lokate could not open it automatically: ${activationError} Reopen the workspace to continue.`
      : `Created ${result.table.key} at ${result.table.path}. Add its first ${destination === 'formats' ? 'format' : 'string'}.`
    if (activationError) lastNotifiedLog = log
  }

  async function requestOpenActiveCsv() {
    if (!workspace || !activeTable?.path || workspaceWritesLocked || busy) return
    if (selectedRowDirty) {
      externalCsvDecisionOpen = true
      await tick()
      externalCsvDecisionDialog?.focus()
      return
    }
    await startExternalCsvEdit()
  }

  async function startExternalCsvEdit() {
    externalCsvDecisionOpen = false
    await run(async () => {
      externalCsvEdit = await invoke('start_external_csv_edit', {
        path: workspace,
        table: selectedTable
      })
      externalCsvEditError = ''
      closeFloatingPanels()
      closeContextMenu()
      log = `Opened ${externalCsvEdit.file_name}. Lokate is read-only until you close the CSV and reload it.`
    })
  }

  async function saveAndOpenExternalCsv() {
    externalCsvDecisionOpen = false
    await saveTranslation()
    if (!selectedRowDirty) await startExternalCsvEdit()
  }

  async function discardAndOpenExternalCsv() {
    externalCsvDecisionOpen = false
    if (selectedRow) await chooseRow(selectedRow, { record: false })
    await startExternalCsvEdit()
  }

  async function reopenExternalCsv() {
    if (!externalCsvEdit || busy) return
    await run(async () => {
      externalCsvEdit = await invoke('reopen_external_csv_edit', { path: workspace })
      log = `Reopened ${externalCsvEdit.file_name}.`
    })
  }

  async function finishExternalCsvEdit() {
    if (!externalCsvEdit || busy) return
    await run(async () => {
      let result
      try {
        result = await invoke('finish_external_csv_edit', { path: workspace })
      } catch (error) {
        externalCsvEditError = String(error).replace(/^Error:\s*/i, '')
        throw error
      }
      externalCsvEdit = null
      externalCsvEditError = ''
      undoState = { can_undo: false, can_redo: false, undo: null, redo: null }
      undoHistoryItems = []
      await applyRefreshedWorkspace(result.workspace)
      await refreshExternalCsvDependentState()
      await refreshUndoState()
      void refreshValidationBadge(workspace)
      log = `Reloaded ${result.session.file_name}. External CSV edits are now available in Lokate.`
    })
  }

  async function loadRows(options = {}) {
    if (!workspace || !selectedTable) return
    const requestTable = selectedTable
    const previousSelection = selectedRow
    const selectionKey = options.selectionKey ?? (options.keepSelection ? selectedRow?.key : '')
    if (!selectionKey) rows = []
    rowsTable = requestTable
    const nextRows = await invoke('list_rows', {
      path: workspace,
      table: requestTable,
      targetLanguage: selectedLanguage
    })
    if (selectedTable !== requestTable) return false
    rows = nextRows
    reconcileStringRowSelection(nextRows)
    const nextSelection = selectionKey ? rows.find((row) => row.key === selectionKey) : null
    if (nextSelection) {
      if (previousSelection) {
        selectedRow = { ...previousSelection, ...nextSelection, key: nextSelection.key }
        draftKey = nextSelection.key
      }
      await chooseRow(nextSelection, { record: false })
      return true
    }
    selectedRow = null
    draftKey = ''
    draftId = ''
    draftValue = ''
    preview = null
    rowRefs = null
    creatingKey = false
    return false
  }

  function setIndeterminate(node, value) {
    node.indeterminate = !!value
    return {
      update(nextValue) {
        node.indeterminate = !!nextValue
      }
    }
  }

  function reconcileStringRowSelection(nextRows = rows) {
    const availableKeys = new Set((nextRows || []).map((row) => row.key))
    const nextSelection = Object.fromEntries(
      Object.keys(selectedStringRowIds).filter((key) => selectedStringRowIds[key] && availableKeys.has(key)).map((key) => [key, true])
    )
    selectedStringRowIds = nextSelection
    if (lastStringSelectionKey && !availableKeys.has(lastStringSelectionKey)) lastStringSelectionKey = ''
  }

  function clearStringRowInspection() {
    rowInspectToken += 1
    selectedRow = null
    draftKey = ''
    draftId = ''
    draftValue = ''
    preview = null
    rowRefs = null
    referenceFocus = null
    creatingKey = false
  }

  async function syncStringRowInspection(nextSelection, preferredRow = null) {
    const remaining = rows.filter((item) => nextSelection[item.key])
    if (!remaining.length) {
      clearStringRowInspection()
      return
    }
    const nextRow = preferredRow && nextSelection[preferredRow.key]
      ? preferredRow
      : remaining.length === 1
        ? remaining[0]
        : null
    if (nextRow && selectedRow?.key !== nextRow.key) {
      await chooseRow(nextRow, { record: false })
    }
  }

  async function handleStringRowSelectionClick(event, row) {
    if (suppressStringSelectionClick) {
      event.preventDefault()
      suppressStringSelectionClick = false
      return
    }
    if (tab !== 'editor' || !row?.key) return
    const toggle = event.ctrlKey || event.metaKey
    const currentIndex = filteredRows.findIndex((item) => item.key === row.key)
    const anchorIndex = filteredRows.findIndex((item) => item.key === lastStringSelectionKey)
    let nextSelection
    if (event?.shiftKey && anchorIndex >= 0 && currentIndex >= 0) {
      nextSelection = toggle ? { ...selectedStringRowIds } : {}
      const [start, end] = anchorIndex < currentIndex ? [anchorIndex, currentIndex] : [currentIndex, anchorIndex]
      for (const item of filteredRows.slice(start, end + 1)) {
        nextSelection[item.key] = true
      }
    } else if (toggle) {
      nextSelection = { ...selectedStringRowIds }
      if (nextSelection[row.key]) delete nextSelection[row.key]
      else nextSelection[row.key] = true
    } else {
      nextSelection = { [row.key]: true }
    }
    selectedStringRowIds = nextSelection
    if (!event.shiftKey || anchorIndex < 0) lastStringSelectionKey = row.key
    bulkContextPreview = ''
    await syncStringRowInspection(nextSelection, row)
  }

  function beginStringRowSelectionDrag(event, row) {
    if (tab !== 'editor' || event.button !== 0 || !row?.key) return
    event.stopPropagation()
    stringSelectionDrag = {
      pointerId: event.pointerId,
      startX: event.clientX,
      startY: event.clientY,
      startKey: row.key,
      visitedKeys: new Set(),
      moved: false
    }
    window.addEventListener('pointermove', handleStringRowSelectionDrag)
    window.addEventListener('pointerup', endStringRowSelectionDrag)
    window.addEventListener('pointercancel', cancelStringRowSelectionDrag)
    window.addEventListener('blur', cancelStringRowSelectionDrag)
  }

  function handleStringRowSelectionDrag(event) {
    if (!stringSelectionDrag || event.pointerId !== stringSelectionDrag.pointerId) return
    if (!stringSelectionDrag.moved) {
      const distance = Math.hypot(event.clientX - stringSelectionDrag.startX, event.clientY - stringSelectionDrag.startY)
      if (distance < 5) return
      stringSelectionDrag = { ...stringSelectionDrag, moved: true }
      applyDraggedStringRowSelection(stringSelectionDrag.startKey)
    }
    const target = document.elementFromPoint(event.clientX, event.clientY)?.closest?.('[data-string-row-key]')
    applyDraggedStringRowSelection(target?.dataset?.stringRowKey)
  }

  function applyDraggedStringRowSelection(rowKey) {
    if (!stringSelectionDrag || !rowKey || stringSelectionDrag.visitedKeys.has(rowKey)) return
    if (!filteredRows.some((row) => row.key === rowKey)) return
    stringSelectionDrag.visitedKeys.add(rowKey)
    const nextSelection = { ...selectedStringRowIds }
    if (nextSelection[rowKey]) delete nextSelection[rowKey]
    else nextSelection[rowKey] = true
    selectedStringRowIds = nextSelection
    lastStringSelectionKey = rowKey
    bulkContextPreview = ''
  }

  function finishStringRowSelectionDrag(suppressClick) {
    const moved = !!stringSelectionDrag?.moved
    stringSelectionDrag = null
    window.removeEventListener('pointermove', handleStringRowSelectionDrag)
    window.removeEventListener('pointerup', endStringRowSelectionDrag)
    window.removeEventListener('pointercancel', cancelStringRowSelectionDrag)
    window.removeEventListener('blur', cancelStringRowSelectionDrag)
    if (moved && suppressClick) {
      suppressStringSelectionClick = true
      window.setTimeout(() => {
        suppressStringSelectionClick = false
      }, 0)
    }
    if (moved) void syncStringRowInspection(selectedStringRowIds)
  }

  function endStringRowSelectionDrag(event) {
    if (stringSelectionDrag && event.pointerId !== stringSelectionDrag.pointerId) return
    finishStringRowSelectionDrag(true)
  }

  function cancelStringRowSelectionDrag() {
    finishStringRowSelectionDrag(false)
  }

  async function toggleVisibleStringSelection(checked) {
    const nextSelection = { ...selectedStringRowIds }
    for (const row of filteredRows) {
      if (checked) nextSelection[row.key] = true
      else delete nextSelection[row.key]
    }
    selectedStringRowIds = nextSelection
    lastStringSelectionKey = filteredRows.at(-1)?.key || ''
    bulkContextPreview = ''
    await syncStringRowInspection(nextSelection)
  }

  function clearStringRowSelection() {
    selectedStringRowIds = {}
    lastStringSelectionKey = ''
    bulkContextPreview = ''
    clearStringRowInspection()
  }

  async function removeStringRowFromSelection(row) {
    if (!row?.key || !selectedStringRowIds[row.key]) return
    const nextSelection = { ...selectedStringRowIds }
    delete nextSelection[row.key]
    selectedStringRowIds = nextSelection
    if (lastStringSelectionKey === row.key) {
      lastStringSelectionKey = rows.findLast((item) => nextSelection[item.key])?.key || ''
    }
    bulkContextPreview = ''
    await syncStringRowInspection(nextSelection)
  }

  function setBulkLanguageScope(value) {
    bulkLanguageScope = value
    bulkContextPreview = ''
  }

  async function showBulkAiContext() {
    const row = selectedStringRows[0]
    const language = bulkSelectedLanguages[0]
    if (!workspace || !row || !language) return
    await run(async () => {
      bulkContextPreview = await invoke('ai_context_prompt', {
        path: workspace,
        table: selectedTable,
        key: row.key,
        language
      })
      log = `Loaded representative AI context for ${selectedStringRowCount} selected strings.`
    })
  }

  async function generateAiForSelectedStrings() {
    if (!multiStringSelectionActive || !bulkAiCells.length) return
    await generateAiForCells(bulkAiCells, `${selectedStringRowCount} selected strings`)
  }

  async function deleteSelectedStrings() {
    if (!workspace || !multiStringSelectionActive || !canEditStructure) return
    const keys = selectedStringRows.map((row) => row.key)
    const confirmed = window.confirm(`Delete ${keys.length} selected strings from ${selectedTable}? You can undo this as one action.`)
    if (!confirmed) return
    await run(async () => {
      const failed = []
      let deleted = 0
      await withUndoGroup(`Delete ${keys.length} selected strings`, 'delete_rows_batch', async () => {
        for (const key of keys) {
          try {
            await invoke('delete_row', { path: workspace, table: selectedTable, key })
            forgetReferenceCompletion(selectedTable, key)
            deleted += 1
            log = `Deleting selected strings: ${deleted}/${keys.length}`
          } catch (error) {
            failed.push({ key, error: String(error) })
          }
        }
      })
      invalidateCompletionItems()
      selectedStringRowIds = Object.fromEntries(failed.map((item) => [item.key, true]))
      lastStringSelectionKey = failed.at(-1)?.key || ''
      bulkContextPreview = ''
      await loadRows()
      if (failed.length && rows.some((row) => row.key === failed[0].key)) {
        await chooseRow({ key: failed[0].key }, { record: false })
      }
      await refreshUndoState()
      log = failed.length
        ? `Deleted ${deleted} string${deleted === 1 ? '' : 's'}. ${failed.length} failed: ${failed.slice(0, 3).map((item) => `${item.key}: ${item.error}`).join(' | ')}`
        : `Deleted ${deleted} selected strings. Use Undo to restore them.`
    })
  }

  async function chooseRow(row, options = {}) {
    if (rowsTable && rowsTable !== selectedTable) return
    const token = ++rowInspectToken
    const inspectTable = selectedTable
    const inspectLanguage = selectedLanguage
    const inspectWorkflowLanguage = selectedLanguage || sourceLanguage
    const active = tables.find((table) => table.key === inspectTable)
    const inspectPreviewTable = previewTableKeyForStylize(stylizedPreviewEnabled, active) || inspectTable
    const inspected = await invoke('inspect_row', {
      path: workspace,
      table: inspectTable,
      key: row.key,
      language: activeRenderLanguage,
      workflowLanguage: inspectWorkflowLanguage,
      previewTable: inspectPreviewTable,
      draft: null
    })
    if (token !== rowInspectToken || selectedTable !== inspectTable || selectedLanguage !== inspectLanguage) return
    selectedRow = inspected.row
    draftKey = selectedRow.key
    draftId = selectedRow.id || ''
    draftValue = selectedRow.values?.[selectedLanguage] || selectedRow.format || ''
    const workflow = inspected.workflow
    status = workflow.status
    comment = workflow.comment
    context = workflow.context
    savedWorkflow = { status, comment, context }
    preview = inspected.preview
    rowRefs = inspected.refs
    referenceFocus = { table: selectedTable, key: selectedRow.key }
    if (tab === 'changes') await refreshKeyHistory()
    if (options.record !== false) {
      recordNavigationHistory({
        tab: isFormatTable ? 'formats' : 'editor',
        table: selectedTable,
        key: selectedRow.key,
        language: selectedLanguage
      })
    }
  }

  function tableVisibleInTab(table, nextTab = tab) {
    if (nextTab === 'formats') return role === 'developer' && table.is_format
    if (nextTab === 'editor') return !table.is_format && (role === 'developer' || table.is_translator)
    return role === 'developer' || table.is_translator
  }

  function cleanEditorTableKey(key = '') {
    return key.replace(/(?:[_\-.]format)$/i, '')
  }

  function dedupeEditorTables(items = []) {
    const preferred = new Map()
    for (const table of items) {
      const identity = cleanEditorTableKey(table.key || '').toLocaleLowerCase()
      const current = preferred.get(identity)
      const cleanKey = (table.key || '').toLocaleLowerCase() === identity
      const currentCleanKey = current && (current.key || '').toLocaleLowerCase() === identity
      if (!current || (cleanKey && !currentCleanKey)) preferred.set(identity, table)
    }
    return [...preferred.values()]
  }

  function selectableTablesForTab(nextTab) {
    const visible = tables.filter((table) => tableVisibleInTab(table, nextTab))
    return nextTab === 'editor' ? dedupeEditorTables(visible) : visible
  }

  async function switchTab(nextTab, options = {}) {
    if (nextTab !== tab) editorContextOpen = false
    tab = nextTab
    if (nextTab !== 'editor' && nextTab !== 'formats') {
      if (nextTab === 'json') await ensureJsonFiles()
      if (nextTab === 'styles' && !selectedStyleName) selectedStyleName = allStyles[0]?.name || ''
      if (nextTab === 'sprites') await ensureSpriteCatalog()
      if (options.record !== false) recordNavigationHistory(nextTab === 'styles' ? currentNavigationLocation() : { tab: nextTab })
      return
    }
    const visible = selectableTablesForTab(nextTab)
    if (!visible.some((table) => table.key === selectedTable)) {
      const first = visible[0]
      selectedTable = first?.key || ''
      selectedLanguage = tableDefaultLanguage(first)
      renderLanguage = first?.languages?.includes(renderLanguage) ? renderLanguage : selectedLanguage
      selectedRow = null
      rows = []
      rowsTable = selectedTable
      if (selectedTable) await loadRows()
    }
    if (options.record !== false) recordNavigationHistory(currentNavigationLocation())
  }

  async function openToolTab(nextTab) {
    if (nextTab === 'references') await analyzeRefs()
    else await switchTab(nextTab)
  }

  async function chooseTable(table, options = {}) {
    selectedTable = table.key
    tableBrowserOpen = false
    selectedLanguage = tableDefaultLanguage(table)
    renderLanguage = table.languages?.includes(renderLanguage) ? renderLanguage : selectedLanguage
    rows = []
    rowsTable = selectedTable
    await loadRows()
    if (options.record !== false) recordNavigationHistory(currentNavigationLocation())
  }

  function tableDefaultLanguage(table) {
    return defaultTableLanguage(table?.languages, state?.source_language)
  }

  function metadataPathKey(value) {
    return (value || '').replaceAll('\\', '/').toLowerCase()
  }

  function sameStylizeVariantGroup(left, right) {
    if (!left || !right || left.key === right.key) return false
    return metadataPathKey(left.path) === metadataPathKey(right.path)
      && !!left.is_translator === !!right.is_translator
      && metadataPathKey(left.output) === metadataPathKey(right.output)
      && metadataPathKey(left.keyword) === metadataPathKey(right.keyword)
      && (left.style || '').toLowerCase() === (right.style || '').toLowerCase()
  }

  function findStylizeVariantPair(table) {
    if (!table?.path) return null
    const sibling = tables.find((candidate) => sameStylizeVariantGroup(table, candidate) && !!candidate.stylize !== !!table.stylize)
    if (!sibling) return null
    const plain = table.stylize ? sibling : table
    const styled = table.stylize ? table : sibling
    return plain && styled ? { plain, styled } : null
  }

  function previewTableKeyForStylize(enabled = stylizedPreviewEnabled, table = activeTable) {
    const pair = findStylizeVariantPair(table)
    if (!pair) return selectedTable
    return enabled ? pair.styled.key : pair.plain.key
  }

  async function setStylizedPreview(enabled) {
    stylizedPreviewEnabled = enabled
    await tick()
    await refreshPreview()
  }

  async function openReferenceInInspector(ref) {
    if (!ref?.table || !ref?.key) return
    await openNavigationLocation({ table: ref.table, key: ref.key }, true)
  }

  async function openJsonReference(ref, record = true) {
    if (!ref?.file) return
    tab = 'json'
    await ensureJsonFiles()
    selectJsonFileByKey(ref.file, ref.path || [])
    await revealJsonPath(ref.path || [])
    if (record) recordNavigationHistory({ tab: 'json', jsonKey: ref.file, jsonPath: (ref.path || []).join('.') })
  }

  async function openSpriteReference(name, record = true) {
    if (!name) return
    tab = 'sprites'
    await ensureSpriteCatalog()
    selectSprite(name)
    if (record) recordNavigationHistory({ tab: 'sprites', sprite: name })
  }

  async function openStyleReference(asset, record = true) {
    if (!asset?.name) return
    await switchTab('styles', { record: false })
    selectedStyleName = asset.name
    styleSearch = ''
    if (record) recordNavigationHistory({ tab: 'styles', style: asset.name })
    await tick()
    requestAnimationFrame(() => {
      Array.from(document.querySelectorAll('[data-style-name]'))
        .find((item) => item.dataset.styleName === selectedStyleName)
        ?.scrollIntoView({ block: 'nearest' })
    })
  }

  function handleSpriteReferenceKeydown(event, name) {
    if (event.key === 'Enter' || event.key === ' ') {
      event.preventDefault()
      openSpriteReference(name)
    }
  }

  function handleArrowScopeKeydown(event) {
    if (!['ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight'].includes(event.key)) return
    const targetTag = event.target?.tagName?.toLowerCase()
    if (['input', 'textarea', 'select'].includes(targetTag) || event.target?.isContentEditable) return
    const scope = event.currentTarget
    const items = [...scope.querySelectorAll('[data-arrow-item]')].filter((item) => !item.disabled && item.offsetParent !== null)
    if (!items.length) return
    const current = event.target?.closest?.('[data-arrow-item]')
    if (!current) {
      if (scope.tagName?.toLowerCase() === 'main' && event.target !== scope) return
      event.preventDefault()
      event.stopPropagation()
      items[0].focus()
      items[0].scrollIntoView({ block: 'nearest', inline: 'nearest' })
      return
    }
    const currentIndex = Math.max(0, items.indexOf(current))
    const next = spatialArrowTarget(items, currentIndex, event.key)
    if (!next) return
    event.preventDefault()
    event.stopPropagation()
    next.focus()
    next.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }

  function toggleFocusRail() {
    railCollapsed = !railCollapsed
    if (typeof localStorage !== 'undefined') localStorage.setItem(railCollapsedKey, String(railCollapsed))
  }

  async function navigateFromRail(nextTab) {
    tableBrowserOpen = false
    if (['editor', 'formats', 'references', 'json', 'styles', 'sprites'].includes(nextTab)) {
      await openToolTab(nextTab)
      return
    }
    await switchTab(nextTab)
  }

  async function keepActiveOptionVisible(scope, index) {
    await tick()
    scope?.querySelectorAll('[role="option"]')?.[index]?.scrollIntoView({ block: 'nearest', inline: 'nearest' })
  }

  function spatialArrowTarget(items, currentIndex, key) {
    const current = items[currentIndex] || items[0]
    if (!current) return null
    const currentRect = current.getBoundingClientRect()
    const cx = currentRect.left + currentRect.width / 2
    const cy = currentRect.top + currentRect.height / 2
    let best = null
    for (const item of items) {
      if (item === current) continue
      const rect = item.getBoundingClientRect()
      const x = rect.left + rect.width / 2
      const y = rect.top + rect.height / 2
      let primary = 0
      let secondary = 0
      if (key === 'ArrowUp') {
        if (y >= cy - 1) continue
        primary = cy - y
        secondary = Math.abs(cx - x)
      } else if (key === 'ArrowDown') {
        if (y <= cy + 1) continue
        primary = y - cy
        secondary = Math.abs(cx - x)
      } else if (key === 'ArrowLeft') {
        if (x >= cx - 1) continue
        primary = cx - x
        secondary = Math.abs(cy - y)
      } else if (key === 'ArrowRight') {
        if (x <= cx + 1) continue
        primary = x - cx
        secondary = Math.abs(cy - y)
      }
      const score = primary * 1000 + secondary
      if (!best || score < best.score) best = { item, score }
    }
    if (best) return best.item
    const fallback = key === 'ArrowUp' || key === 'ArrowLeft' ? currentIndex - 1 : currentIndex + 1
    return items[Math.max(0, Math.min(items.length - 1, fallback))]
  }

  function selectJsonPathFromEvent(event, path) {
    if (event.key && event.key !== 'Enter' && event.key !== ' ') return
    if (event.key) event.preventDefault()
    selectedJsonPath = path
  }

  function currentNavigationLocation() {
    const location = { tab }
    if (tab === 'editor' || tab === 'formats') {
      location.table = selectedTable
      location.key = selectedRow?.key || ''
      location.language = selectedLanguage
    } else if (tab === 'references' && referenceFocus) {
      location.table = referenceFocus.table
      location.key = referenceFocus.key
      location.language = selectedLanguage
    } else if (tab === 'json') {
      location.jsonKey = selectedJsonKey
      location.jsonPath = selectedJsonPath.join('.')
    } else if (tab === 'sprites') {
      location.sprite = selectedSpriteName
    } else if (tab === 'styles') {
      location.style = selectedStyleName
    }
    return location
  }

  function recordNavigationHistory(location) {
    if (!location?.tab && !location?.table) return
    const normalized = { ...location }
    if (!normalized.tab && normalized.table) {
      const table = tables.find((item) => item.key === normalized.table)
      normalized.tab = table?.is_format ? 'formats' : 'editor'
    }
    const current = navigationHistory[navigationHistoryIndex]
    if (sameNavigationLocation(current, normalized)) return
    const next = navigationHistory.slice(0, navigationHistoryIndex + 1)
    next.push(normalized)
    navigationHistory = next.slice(-100)
    navigationHistoryIndex = navigationHistory.length - 1
  }

  function sameNavigationLocation(a, b) {
    return a && b
      && a.tab === b.tab
      && (a.table || '') === (b.table || '')
      && (a.key || '') === (b.key || '')
      && (a.language || '') === (b.language || '')
      && (a.jsonKey || '') === (b.jsonKey || '')
      && (a.jsonPath || '') === (b.jsonPath || '')
      && (a.sprite || '') === (b.sprite || '')
      && (a.style || '') === (b.style || '')
  }

  async function openNavigationLocation(location, record) {
    if (location?.tab === 'references') {
      tab = 'references'
      if (location.table && location.key) {
        await loadReferenceDetails({ table: location.table, key: location.key }, false)
      }
      if (record) recordNavigationHistory(location)
      return true
    }
    if (location?.tab === 'json') {
      tab = 'json'
      await ensureJsonFiles()
      if (location.jsonKey) selectJsonFileByKey(location.jsonKey, pathStringToArray(location.jsonPath || ''))
      if (record) recordNavigationHistory(location)
      return true
    }
    if (location?.tab === 'sprites') {
      tab = 'sprites'
      await ensureSpriteCatalog()
      if (location.sprite) selectSprite(location.sprite)
      if (record) recordNavigationHistory(location)
      return true
    }
    if (location?.tab === 'styles') {
      tab = 'styles'
      if (location.style) selectedStyleName = location.style
      if (record) recordNavigationHistory(currentNavigationLocation())
      return true
    }
    if (!location?.table) {
      tab = location?.tab || tab
      if (record) recordNavigationHistory(currentNavigationLocation())
      return true
    }
    const ref = location
    const table = tables.find((item) => item.key === ref.table)
    if (!table) {
      log = `Reference table not found: ${ref.table}`
      return false
    }
    tab = table.is_format ? 'formats' : 'editor'
    selectedTable = table.key
    selectedLanguage = location.language && table.languages?.includes(location.language)
      ? location.language
      : tableDefaultLanguage(table)
    renderLanguage = table.languages?.includes(renderLanguage) ? renderLanguage : selectedLanguage
    rows = await invoke('list_rows', {
      path: workspace,
      table: selectedTable,
      targetLanguage: selectedLanguage
    })
    rowsTable = selectedTable
    if (!ref.key) {
      selectedRow = null
      draftKey = ''
      draftId = ''
      preview = null
      rowRefs = null
      if (record) recordNavigationHistory(currentNavigationLocation())
      log = `Opened ${ref.table}`
      return true
    }
    const row = rows.find((item) => item.key === ref.key)
    if (!row) {
      selectedRow = null
      draftKey = ''
      draftId = ''
      preview = null
      rowRefs = null
      query = ref.key
      log = `Reference key not found: ${ref.table}#${ref.key}`
      return false
    }
    query = ref.key
    await chooseRow(row, { record })
    log = `Opened ${ref.table}#${ref.key}`
    return true
  }

  async function goNavigationHistory(delta) {
    const nextIndex = navigationHistoryIndex + delta
    if (nextIndex < 0 || nextIndex >= navigationHistory.length) return
    const location = navigationHistory[nextIndex]
    const opened = await openNavigationLocation(location, false)
    if (opened) navigationHistoryIndex = nextIndex
  }

  function clampNumber(value, min, max) {
    return Math.min(Math.max(value, min), Math.max(min, max))
  }

  function contextMenuPosition(event, actionCount = 6) {
    const rect = event.currentTarget?.getBoundingClientRect?.()
    const clientX = event.clientX || rect?.left || contextMenuViewportPadding
    const clientY = event.clientY || (rect ? rect.bottom : contextMenuViewportPadding)
    const width = contextMenuWidth
    const height = Math.min(window.innerHeight - contextMenuViewportPadding * 2, 16 + actionCount * 34)
    return {
      x: clampNumber(clientX, contextMenuViewportPadding, window.innerWidth - width - contextMenuViewportPadding),
      y: clampNumber(clientY, contextMenuViewportPadding, window.innerHeight - height - contextMenuViewportPadding)
    }
  }

  function openRowContextMenu(event, row) {
    event.preventDefault()
    event.stopPropagation()
    contextMenu = {
      type: 'row',
      ...contextMenuPosition(event, 8),
      row,
      table: selectedTable,
      tableInfo: activeTable
    }
  }

  function openTableContextMenu(event, table) {
    event.preventDefault()
    event.stopPropagation()
    contextMenu = { type: 'table', ...contextMenuPosition(event, 7), table }
  }

  function handleTableInfoKeydown(event) {
    if (!activeTable || (event.key !== 'Enter' && event.key !== ' ')) return
    openTableContextMenu(event, activeTable)
  }

  function closeContextMenu() {
    contextMenu = null
  }

  function handleWindowClick(event) {
    closeContextMenu()
    if (
      jsonCompletion
      && event.target !== jsonCompletion.target
      && !event.target?.closest?.('.json-autocomplete-menu')
    ) {
      closeJsonCompletion()
    }
    if (tableBrowserOpen && !event.target?.closest?.('.table-browser-pane, .table-browser-trigger')) {
      tableBrowserOpen = false
    }
    for (const details of document.querySelectorAll('details[data-dropdown][open]')) {
      if (!details.contains(event.target)) details.removeAttribute('open')
    }
  }

  async function openNewWorkspaceFromMenu() {
    workspaceActions?.removeAttribute('open')
    await chooseWorkspace()
  }

  async function openRecentWorkspaceFromMenu(path) {
    workspaceActions?.removeAttribute('open')
    await openWorkspace(path)
  }

  function handleWorkspaceActionsToggle(event) {
    handleDropdownToggle(event)
    if (!event.currentTarget.open) {
      event.currentTarget.querySelector('.recent-workspace-disclosure')?.removeAttribute('open')
    }
  }

  function handleDropdownToggle(event) {
    const current = event.currentTarget
    if (!current.open) return
    for (const details of document.querySelectorAll('details[data-dropdown][open]')) {
      if (details !== current) details.removeAttribute('open')
    }
  }

  function handleContextMenuKeydown(event) {
    if (activeInputLayer !== 'contextMenu') return
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
      focusActiveSearch(event)
      return
    }
    if (event.key === 'Escape') closeContextMenu()
  }

  function handleInputLayerEventCapture(event) {
    if (event.type === 'keydown' && handleJsonCompletionKeydown(event)) return
    const layer = activeInputLayer
    if (layer === 'app') return
    if (eventTargetInInputLayer(event, layer)) return

    event.preventDefault()
    event.stopPropagation()
    event.stopImmediatePropagation?.()

    if (event.type === 'keydown' && event.key === 'Escape') {
      closeTopInputLayer(layer)
    } else if (event.type !== 'keydown') {
      closeFloatingInputLayer(layer)
    }
  }

  function eventTargetInInputLayer(event, layer) {
    return !!event.target?.closest?.(`[data-input-layer="${layer}"]`)
  }

  function closeFloatingInputLayer(layer = activeInputLayer) {
    if (layer === 'contextMenu') closeContextMenu()
    else if (layer === 'aliasExpand') closeAliasExpandPicker()
    else if (layer === 'createTablePicker') createTablePickerOpen = false
    else if (layer === 'sourceRef') sourceRefOpen = false
    else if (layer === 'referenceKey') referenceKeyOpen = false
  }

  function closeTopInputLayer(layer = activeInputLayer) {
    if (layer === 'contextMenu') closeContextMenu()
    else if (layer === 'commandPalette') closeCommandPalette()
    else if (layer === 'quickFix') closeQuickFixModal()
    else if (layer === 'publish') publishModalOpen = false
    else if (layer === 'externalCsvDecision') externalCsvDecisionOpen = false
    else if (layer === 'refreshConfirmation') closeRefreshConfirmation()
    else if (layer === 'starterWorkspace') closeStarterWorkspaceDialog()
    else if (layer === 'newTable') closeNewTableDialog()
    else if (layer === 'aliasExpand') closeAliasExpandPicker()
    else if (layer === 'createTablePicker') createTablePickerOpen = false
    else if (layer === 'sourceRef') sourceRefOpen = false
    else if (layer === 'referenceKey') referenceKeyOpen = false
    else if (layer === 'editorContext') closeEditorContext()
    else if (layer === 'composer') closeComposer()
  }

  async function handleGlobalKeydown(event) {
    if (activeInputLayer === 'aiOperation') {
      event.preventDefault()
      event.stopPropagation()
      return
    }
    if (await handleGenericReferenceAliasShortcut(event)) return
    if (activeInputLayer !== 'app' && activeInputLayer !== 'commandPalette') {
      if (event.key === 'Escape') {
        event.preventDefault()
        event.stopPropagation()
        closeTopInputLayer()
      } else if (eventTargetAcceptsText(event) && (event.ctrlKey || event.metaKey || event.altKey)) {
        return
      } else if (event.ctrlKey || event.metaKey || event.altKey) {
        event.preventDefault()
        event.stopPropagation()
      }
      return
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'k') {
      event.preventDefault()
      event.stopPropagation()
      openCommandPalette()
      return
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
      focusActiveSearch(event)
      return
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 's') {
      event.preventDefault()
      event.stopPropagation()
      saveCurrentContext()
      return
    }
    if (commandPaletteOpen) {
      handleCommandPaletteKeydown(event)
      return
    }
    if (event.key === 'Escape') {
      closeFloatingPanels()
      closeContextMenu()
      return
    }
    if (eventTargetAcceptsText(event)) return
    const key = event.key.toLowerCase()
    if ((event.ctrlKey || event.metaKey) && key === 'z') {
      event.preventDefault()
      event.stopPropagation()
      if (!workspaceWritesLocked) performUndoRedo(event.shiftKey ? 'redo' : 'undo')
      return
    }
    if ((event.ctrlKey || event.metaKey) && key === 'y') {
      event.preventDefault()
      event.stopPropagation()
      if (!workspaceWritesLocked) performUndoRedo('redo')
      return
    }
    if (event.altKey && event.key === 'ArrowLeft') {
      event.preventDefault()
      event.stopPropagation()
      goNavigationHistory(-1)
      return
    }
    if (event.altKey && event.key === 'ArrowRight') {
      event.preventDefault()
      event.stopPropagation()
      goNavigationHistory(1)
      return
    }
    if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'n') {
      event.preventDefault()
      event.stopPropagation()
      if (canStartNewKey()) startCreateKey()
      return
    }
    if ((event.ctrlKey || event.metaKey) && event.key === 'Enter') {
      event.preventDefault()
      event.stopPropagation()
      if (role === 'developer' && workspace && !workspaceWritesLocked) generate(false)
    }
  }

  async function focusViewSearch(event) {
    event.preventDefault()
    event.stopPropagation()
    const target = searchInputForCurrentView()
    if (!target) return
    await tick()
    target.focus()
    target.select?.()
  }

  async function focusActiveSearch(event) {
    event.preventDefault()
    event.stopPropagation()
    if (commandPaletteOpen) {
      await tick()
      commandPaletteInput?.focus()
      commandPaletteInput?.select?.()
      return
    }
    await focusViewSearch(event)
  }

  function searchInputForCurrentView() {
    if (tab === 'editor' || tab === 'formats') return rowSearchInput || tableSearchInput
    if (tab === 'references') return referenceSearchInput
    if (tab === 'issues') return issueSearchInput
    if (tab === 'json') return jsonTextSearchInput || jsonFileSearchInput
    if (tab === 'styles') return styleSearchInput
    if (tab === 'sprites') return spriteSearchInput
    return null
  }

  function eventTargetAcceptsText(event) {
    const tag = event.target?.tagName?.toLowerCase()
    return ['input', 'textarea', 'select'].includes(tag) || event.target?.isContentEditable
  }

  function canStartNewKey() {
    return !!workspace && !workspaceWritesLocked && canEditStructure && !!createTargetTables().length
  }

  function canSaveCurrentContext() {
    if (creatingKey || !workspace || workspaceWritesLocked) return false
    if ((tab === 'editor' || tab === 'formats') && selectedRow && canEditText) return true
    if (tab === 'json') return !!selectedJsonKey && jsonDirty && jsonParseResult.ok
    if (tab === 'styles') return styleDirty
    if (tab !== 'settings') return false
    if (settingsCategory === 'ai') return appSettingsDirty
    if (settingsCategory === 'glossary') return glossaryDirty
    if (settingsCategory === 'context') return gameContextDirty
    if (settingsCategory === 'aliases') return referenceAliasDirty
    return false
  }

  async function saveCurrentContext() {
    if (!canSaveCurrentContext()) {
      log = 'Nothing to save.'
      return
    }
    if (tab === 'editor' || tab === 'formats') {
      await saveTranslation()
    } else if (tab === 'json') {
      await saveJsonDraft()
    } else if (tab === 'styles') {
      await saveStyles()
    } else if (settingsCategory === 'ai') {
      await saveAppSettings()
    } else if (settingsCategory === 'glossary') {
      await saveGlossary()
    } else if (settingsCategory === 'context') {
      await saveGameContext()
    } else if (settingsCategory === 'aliases') {
      saveReferenceAliases()
    }
  }

  function openCommandPalette() {
    commandPaletteOpen = true
    commandPaletteQuery = ''
    commandPaletteCategory = 'all'
    commandPaletteIndex = 0
    commandPaletteCompletionItems = []
    commandPaletteCompletionQuery = ''
    commandPaletteScrollTop = 0
    commandPaletteFocusToken += 1
    focusCommandPalette(commandPaletteFocusToken)
    closeFloatingPanels()
    closeContextMenu()
  }

  function closeCommandPalette() {
    commandPaletteOpen = false
    commandPaletteQuery = ''
    commandPaletteCategory = 'all'
    commandPaletteIndex = 0
    commandPaletteCompletionItems = []
    commandPaletteCompletionQuery = ''
    commandPaletteScrollTop = 0
  }

  async function focusCommandPalette(token) {
    await tick()
    if (!commandPaletteOpen || token !== commandPaletteFocusToken) return
    commandPaletteInput?.focus()
    commandPaletteInput?.select?.()
  }

  function moveCommandPaletteSelection(delta) {
    if (!filteredCommandPaletteItems.length) return
    commandPaletteIndex = (commandPaletteIndex + delta + filteredCommandPaletteItems.length) % filteredCommandPaletteItems.length
    scrollCommandPaletteSelectionIntoView()
  }

  async function scrollCommandPaletteSelectionIntoView() {
    await tick()
    const top = commandPaletteIndex * COMMAND_PALETTE_ITEM_HEIGHT
    const bottom = top + COMMAND_PALETTE_ITEM_HEIGHT
    const viewTop = commandPaletteResults?.scrollTop || 0
    const viewBottom = viewTop + (commandPaletteResults?.clientHeight || commandPaletteResultsHeight)
    if (top < viewTop) {
      commandPaletteResults.scrollTop = top
    } else if (bottom > viewBottom) {
      commandPaletteResults.scrollTop = bottom - (commandPaletteResults?.clientHeight || commandPaletteResultsHeight)
    }
  }

  function handleCommandPaletteResultsScroll(event) {
    commandPaletteScrollTop = event.currentTarget.scrollTop
  }

  function handleCommandPaletteKeydown(event) {
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      event.stopPropagation()
      moveCommandPaletteSelection(1)
    } else if (event.key === 'ArrowUp') {
      event.preventDefault()
      event.stopPropagation()
      moveCommandPaletteSelection(-1)
    } else if (event.key === 'Enter') {
      event.preventDefault()
      event.stopPropagation()
      runCommandPaletteItem(filteredCommandPaletteItems[commandPaletteIndex])
    } else if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      closeCommandPalette()
    }
  }

  function rememberCommand(command) {
    const id = command?.baseId || command?.id
    if (!id) return
    recentCommandIds = [
      id,
      ...recentCommandIds.filter((item) => item !== id)
    ].slice(0, maxRecentCommands)
    if (typeof localStorage !== 'undefined') {
      localStorage.setItem(recentCommandPaletteKey, JSON.stringify(recentCommandIds))
    }
  }

  function handleCommandPaletteInput(event) {
    commandPaletteQuery = event.currentTarget.value
    commandPaletteIndex = 0
    commandPaletteScrollTop = 0
    if (commandPaletteResults) commandPaletteResults.scrollTop = 0
    scheduleCommandPaletteCompletionSearch(commandPaletteQuery)
    warmCommandPaletteAssets(commandPaletteCategory, commandPaletteQuery)
  }

  function setCommandPaletteCategory(category) {
    commandPaletteCategory = category
    commandPaletteIndex = 0
    warmCommandPaletteAssets(category, commandPaletteQuery)
  }

  function scheduleCommandPaletteCompletionSearch(queryText) {
    if (commandPaletteCompletionTimer) clearTimeout(commandPaletteCompletionTimer)
    const backendQuery = commandPaletteBackendQuery(queryText)
    if (!backendQuery || backendQuery.length < 2 || !workspace) {
      commandPaletteCompletionItems = []
      commandPaletteCompletionQuery = ''
      return
    }
    commandPaletteCompletionTimer = setTimeout(() => {
      loadCommandPaletteCompletionItems(backendQuery)
    }, 120)
  }

  function commandPaletteBackendQuery(queryText) {
    const terms = searchTerms(queryText)
    if (!terms.length) return ''
    return terms.sort((left, right) => right.length - left.length)[0]
  }

  async function loadCommandPaletteCompletionItems(queryText) {
    const token = ++commandPaletteCompletionToken
    try {
      const items = await invoke('completion_items', {
        path: workspace,
        query: queryText,
        limit: 80
      })
      if (token !== commandPaletteCompletionToken || !commandPaletteOpen) return
      commandPaletteCompletionQuery = queryText
      commandPaletteCompletionItems = items || []
    } catch (error) {
      if (token === commandPaletteCompletionToken) log = String(error)
    }
  }

  async function runCommandPaletteItem(command) {
    if (!command || command.disabled) return
    closeCommandPalette()
    try {
      rememberCommand(command)
      await command.run()
    } catch (error) {
      log = String(error)
    }
  }

  function fuzzyCommandPaletteItems(commands, queryText, limit, category = 'all') {
    const categoryCommands = commands.filter((command) => commandPaletteMatchesCategory(command, category))
    const q = normalizeSearchText(queryText)
    if (!q) return rankCommandPaletteItems(categoryCommands).slice(0, limit)
    const queryTerms = expandCommandQueryTerms(q)
    const scored = nucleoScoreEntries(
      categoryCommands.map((command) => ({ item: command, search: commandSearchText(command) })),
      commandPaletteQueryPatterns(q, queryTerms),
      limit * 4
    ).map((entry) => ({
      item: entry.item,
      score: commandPaletteScore(entry.item, entry.score, q, queryTerms)
    }))
    scored.sort((a, b) => a.score - b.score)
    const enabled = scored.filter((entry) => !entry.item.disabled)
    const disabled = scored.filter((entry) => entry.item.disabled)
    const ordered = enabled.length ? [...enabled, ...disabled] : disabled
    return ordered.slice(0, limit).map((entry) => entry.item)
  }

  function rankCommandPaletteItems(commands) {
    return [...commands].sort((left, right) =>
      commandPaletteRank(left) - commandPaletteRank(right)
      || String(left.label || '').localeCompare(String(right.label || ''), undefined, { numeric: true, sensitivity: 'base' })
    )
  }

  function commandPaletteRank(command) {
    const recentIndex = recentCommandIds.indexOf(command.baseId || command.id)
    if (recentIndex >= 0) return recentIndex - 1000
    if (command.disabled) return 1000
    if (commandPaletteCategoryFor(command) === 'actions') return 0
    if (commandPaletteWorkspaceSection(command.section)) return 100
    return 200
  }

  function commandPaletteQueryPatterns(queryText, queryTerms = expandCommandQueryTerms(queryText)) {
    return [...new Set([
      queryText,
      queryTerms.join(' ')
    ].filter(Boolean))]
  }

  function commandPaletteScore(command, nucleoScore, queryText, queryTerms) {
    const workspaceBoost = commandPaletteWorkspaceSection(command.section) ? -35 : 0
    const recentIndex = recentCommandIds.indexOf(command.baseId || command.id)
    const recentBoost = recentIndex >= 0 ? -80 + recentIndex : 0
    const firstTerm = queryTerms[0] || queryText
    const labelBoost = firstTerm && normalizeSearchText(command.label).includes(firstTerm) ? -15 : 0
    const disabledPenalty = command.disabled ? 40 : 0
    return -nucleoScore + workspaceBoost + recentBoost + labelBoost + disabledPenalty
  }

  function buildCommandPaletteCategories(commands) {
    return commandPaletteCategoryOptions.map((option) => ({
      ...option,
      count: option.id === 'all'
        ? commands.length
        : commands.filter((command) => commandPaletteMatchesCategory(command, option.id)).length
    }))
  }

  function commandPaletteMatchesCategory(command, category) {
    if (category === 'all') return true
    if (command.id === 'key:new' && category === 'keys') return true
    return commandPaletteCategoryFor(command) === category
  }

  function commandPaletteCategoryFor(command) {
    if (['Workspace', 'Actions', 'Navigation', 'Settings', 'Recent Workspaces'].includes(command.section)) return 'actions'
    if (['Keys', 'Rows', 'References', 'Key Suggestions', 'Tables'].includes(command.section)) return 'keys'
    if (['JSON References', 'JSON Files', 'JSON Suggestions'].includes(command.section)) return 'json'
    if (command.section === 'Sprites') return 'sprites'
    if (command.section === 'Styles') return 'styles'
    return 'all'
  }

  function commandPaletteWorkspaceSection(section) {
    return [
      'Key Suggestions',
      'JSON Suggestions',
      'Keys',
      'References',
      'JSON References',
      'JSON Files',
      'Sprites',
      'Styles',
      'Tables',
      'Rows'
    ].includes(section)
  }

  function expandCommandQueryTerms(queryText) {
    const aliases = {
      ref: ['ref', 'reference'],
      refs: ['ref', 'reference'],
      reference: ['ref', 'reference'],
      references: ['ref', 'reference'],
      jsonref: ['json', 'ref', 'reference'],
      jsonrefs: ['json', 'ref', 'reference'],
      sprite: ['sprite'],
      sprites: ['sprite'],
      key: ['key'],
      keys: ['key'],
      row: ['row', 'key'],
      rows: ['row', 'key'],
      validation: ['validation']
    }
    return searchTerms(queryText).flatMap((term) => aliases[term] || [term])
  }

  function commandSearchText(command) {
    return `${command.id || ''} ${command.section || ''} ${command.label || ''} ${command.description || ''} ${command.keywords || ''} ${command.shortcut || ''}`.toLowerCase()
  }

  function commandPreviewParts(command) {
    const value = command?.preview || command?.description || ''
    const rendered = commandRenderedPreview(value)
    return rendered ? productionTextParts(rendered) : []
  }

  function commandItem(id, section, label, options = {}) {
    return {
      id,
      baseId: options.baseId || id,
      section,
      label,
      description: options.description || '',
      preview: options.preview || options.description || '',
      keywords: options.keywords || '',
      shortcut: options.shortcut || '',
      disabled: !!options.disabled,
      run: options.run || (() => {})
    }
  }

  function buildCommandPaletteItems() {
    return uniqueCommandPaletteItems([
      ...commandPaletteSuggestionItems(),
      ...appCommandItems(),
      ...navigationCommandItems(),
      ...settingsCommandItems(),
      ...recentWorkspaceCommandItems(),
      ...tableCommandItems(),
      ...rowCommandItems(),
      ...jsonFileCommandItems(),
      ...spriteCommandItems(),
      ...styleCommandItems()
    ])
  }

  function uniqueCommandPaletteItems(commands) {
    const seen = new Map()
    return commands.map((command) => {
      const count = seen.get(command.id) || 0
      seen.set(command.id, count + 1)
      return count === 0 ? command : { ...command, id: `${command.id}:duplicate-${count + 1}` }
    })
  }

  function appCommandItems() {
    return [
      commandItem('workspace:browse', 'Workspace', 'Browse for workspace', {
        keywords: 'open choose folder',
        disabled: workspaceWritesLocked,
        run: chooseWorkspace
      }),
      commandItem('workspace:open', 'Workspace', 'Open current workspace path', {
        description: workspace || 'No workspace path entered',
        keywords: 'load reload',
        disabled: !workspace || workspaceWritesLocked,
        run: () => openWorkspace()
      }),
      commandItem('save:current', 'Actions', 'Save current view', {
        shortcut: 'Ctrl/Cmd+S',
        keywords: 'write persist translation json settings glossary context styles',
        disabled: !canSaveCurrentContext(),
        run: saveCurrentContext
      }),
      commandItem('edit:undo', 'Actions', 'Undo last change', {
        description: undoSummaryLabel(undoState.undo) || 'No edit to undo',
        shortcut: 'Ctrl/Cmd+Z',
        keywords: 'history revert rollback',
        disabled: !undoState.can_undo || workspaceWritesLocked,
        run: () => performUndoRedo('undo')
      }),
      commandItem('edit:redo', 'Actions', 'Redo last change', {
        description: undoSummaryLabel(undoState.redo) || 'No edit to redo',
        shortcut: 'Ctrl/Cmd+Y',
        keywords: 'history restore reapply',
        disabled: !undoState.can_redo || workspaceWritesLocked,
        run: () => performUndoRedo('redo')
      }),
      commandItem('key:new', 'Actions', 'New key', {
        shortcut: 'Ctrl/Cmd+N',
        keywords: 'create row string',
        disabled: !canStartNewKey(),
        run: startCreateKey
      }),
      commandItem('workspace:validate', 'Actions', 'Validate workspace', {
        keywords: 'validation diagnostics check',
        disabled: !workspace,
        run: validate
      }),
      commandItem('workspace:references', 'Actions', 'Inspect references', {
        keywords: 'refs usages dependencies',
        disabled: !workspace,
        run: analyzeRefs
      }),
      commandItem('package:import', 'Actions', 'Import translator package', {
        keywords: 'translator package',
        disabled: !workspace || role !== 'developer' || workspaceWritesLocked,
        run: importLanguagePackage
      }),
      commandItem('package:merge', 'Actions', 'Merge all packages', {
        keywords: 'translator packages import',
        disabled: !workspace || role !== 'developer' || workspaceWritesLocked,
        run: mergeAllPackages
      }),
      commandItem('release:publish', 'Actions', 'Publish localization version', {
        keywords: 'release snapshot version',
        disabled: !workspace || role !== 'developer' || workspaceWritesLocked,
        run: openPublishModal
      }),
      commandItem('workspace:generate', 'Actions', 'Generate outputs', {
        shortcut: 'Ctrl/Cmd+Enter',
        keywords: 'build final csv export',
        disabled: !workspace || role !== 'developer' || workspaceWritesLocked,
        run: () => generate(false)
      }),
      commandItem('package:export-language', 'Actions', 'Export my language', {
        keywords: 'translator package language',
        disabled: !workspace || !activeTable?.is_translator,
        run: exportLanguagePackage
      })
    ]
  }

  function commandPaletteSuggestionItems() {
    const seen = new Set()
    return commandPaletteCompletionItems
      .filter((item) => item.kind === 'reference' || item.kind === 'json')
      .filter((item) => {
        const key = `${item.kind}:${item.label}`
        if (seen.has(key)) return false
        seen.add(key)
        return true
      })
      .map((item) => commandItem(`suggestion:${item.kind}:${item.label}`, item.kind === 'json' ? 'JSON Suggestions' : 'Key Suggestions', item.label, {
        description: item.preview || item.value || (commandPaletteCompletionQuery ? `Matched ${commandPaletteCompletionQuery}` : ''),
        preview: item.preview || '',
        keywords: `workspace suggestion recommend ${item.kind} ref reference json key ${item.value || ''} ${item.preview || ''}`,
        disabled: !workspace,
        run: () => openCompletionCommand(item)
      }))
  }

  function navigationCommandItems() {
    const commands = [
      commandItem('nav:back', 'Navigation', 'Go back', {
        shortcut: 'Alt+Left',
        disabled: !canNavigateBack,
        run: () => goNavigationHistory(-1)
      }),
      commandItem('nav:forward', 'Navigation', 'Go forward', {
        shortcut: 'Alt+Right',
        disabled: !canNavigateForward,
        run: () => goNavigationHistory(1)
      }),
      commandItem('nav:home', 'Navigation', 'Home', { run: () => switchTab('home') }),
      commandItem('nav:editor', 'Navigation', 'Translation', { disabled: !workspace, run: () => switchTab('editor') }),
      commandItem('nav:references', 'Navigation', 'References', { disabled: !workspace, run: analyzeRefs }),
      commandItem('nav:json', 'Navigation', 'JSON', { disabled: !workspace, run: () => switchTab('json') }),
      commandItem('nav:styles', 'Navigation', 'Style data', { disabled: !workspace, run: () => switchTab('styles') }),
      commandItem('nav:sprites', 'Navigation', 'Sprites', { disabled: !workspace, run: () => switchTab('sprites') }),
      commandItem('nav:changes', 'Navigation', 'Changes', {
        description: staleState?.stale?.length ? `${staleState.stale.length} stale cell(s)` : '',
        disabled: !workspace,
        run: refreshChanges
      }),
      commandItem('nav:settings', 'Navigation', 'Settings', { run: () => switchTab('settings') })
    ]
    if (role === 'developer') {
      commands.splice(4, 0, commandItem('nav:formats', 'Navigation', 'Formats', {
        disabled: !workspace,
        run: () => switchTab('formats')
      }))
    }
    return commands
  }

  function settingsCommandItems() {
    return settingsCommandSections.map((section) => commandItem(`settings:${section.id}`, 'Settings', section.label, {
      keywords: section.keywords,
      run: () => openSettingsCategory(section.id)
    }))
  }

  function recentWorkspaceCommandItems() {
    return recentWorkspaces.map((recent) => commandItem(`recent:${recent}`, 'Recent Workspaces', recentWorkspaceName(recent), {
      description: recent,
      keywords: 'open workspace recent',
      disabled: workspaceWritesLocked,
      run: () => openWorkspace(recent)
    }))
  }

  function tableCommandItems() {
    return visibleTables
      .map((table) => commandItem(`table:${table.key}`, 'Tables', table.key, {
        description: table.path || table.output || '',
        keywords: `${table.output || ''} ${table.is_format ? 'format' : 'translator'}`,
        disabled: !workspace,
        run: () => openNavigationLocation({ table: table.key, language: tableDefaultLanguage(table) }, true)
      }))
  }

  function rowCommandItems() {
    return filteredRows.map((row) => commandItem(`row:${selectedTable}:${row.key}`, 'Rows', row.key, {
      description: selectedTable ? `${selectedTable}#${row.key}` : row.key,
      preview: commandRowPreview(row),
      keywords: `${row.id || ''} ${row.source || ''} ${row.target || ''}`,
      disabled: !workspace || !selectedTable,
      run: () => openNavigationLocation({ table: selectedTable, key: row.key, language: selectedLanguage }, true)
    }))
  }

  function commandRowPreview(row) {
    const value = row?.target || row?.source || row?.format || ''
    return commandRenderedPreview(value)
  }

  function commandRenderedPreview(value, depth = 0, seen = new Set()) {
    if (!value) return ''
    const text = String(value)
    if (depth > 6) return text
    const parsed = parseFormatCall(text)
    if (parsed) {
      const refKey = `${parsed.table}#${parsed.key}`
      if (seen.has(refKey)) return text
      const template = commandReferenceRawPreview(parsed)
      if (template) {
        const nextSeen = new Set(seen)
        nextSeen.add(refKey)
        const names = formatArgumentNames(template)
        const values = {}
        parsed.args.forEach((argValue, index) => {
          values[names[index] || String(index)] = commandRenderedPreview(argValue, depth + 1, nextSeen)
        })
        return commandRenderedPreview(applyFormatSamples(template, values), depth + 1, nextSeen)
      }
    }
    const ref = parseSingleCsvReference(text)
    if (ref?.table && ref?.key) {
      const refKey = `${ref.table}#${ref.key}`
      if (seen.has(refKey)) return text
      const raw = commandReferenceRawPreview(ref)
      if (raw) {
        const nextSeen = new Set(seen)
        nextSeen.add(refKey)
        return commandRenderedPreview(raw, depth + 1, nextSeen)
      }
    }
    const jsonRef = parseSingleJsonReference(text)
    if (jsonRef) {
      const jsonValue = commandJsonReferenceValue(jsonRef)
      return jsonValue == null ? text : commandPreviewScalar(jsonValue)
    }
    return text
  }

  function commandReferenceRawPreview(ref) {
    if (!ref?.table || !ref?.key) return ''
    if (ref.table === selectedTable) {
      const row = rows.find((item) => item.key === ref.key)
      if (row) return row.target || row.source || row.format || ''
    }
    const label = `${ref.table}#${ref.key}`
    const item = completionItemLookup.get(`reference:${label}`)
    return item?.preview || item?.value || ''
  }

  function buildCompletionItemLookup(items) {
    const map = new Map()
    for (const item of items || []) {
      map.set(`${item.kind}:${item.label}`, item)
    }
    return map
  }

  function mergeCompletionItems(items, localItems) {
    const merged = new Map()
    for (const item of localItems || []) {
      merged.set(`${item.kind}:${item.label}`, item)
    }
    for (const item of items || []) {
      const key = `${item.kind}:${item.label}`
      if (!merged.has(key)) merged.set(key, item)
    }
    return [...merged.values()]
  }

  function rememberReferenceCompletion(table, key, preview = '') {
    if (!table || !key) return
    const label = `${table}#${key}`
    const item = {
      kind: 'reference',
      label,
      value: `[${label}]`,
      preview: preview || ''
    }
    const itemKey = `reference:${label}`
    localCompletionItems = [
      item,
      ...localCompletionItems.filter((existing) => `${existing.kind}:${existing.label}` !== itemKey)
    ].slice(0, 200)
  }

  function forgetReferenceCompletion(table, key) {
    if (!table || !key) return
    const itemKey = `reference:${table}#${key}`
    localCompletionItems = localCompletionItems.filter((item) => `${item.kind}:${item.label}` !== itemKey)
  }

  function parseSingleJsonReference(value) {
    const match = (value || '').trim().match(/^\[(?:json|j)\.([^\]]+)\]$/)
    return match ? parseJsonReferenceBody(match[1]) : null
  }

  function commandJsonReferenceValue(ref) {
    if (!ref?.file) return null
    const file = jsonFiles.find((item) => item.key === ref.file)
    if (!file) return null
    let current = file.value
    for (const segment of ref.path || []) {
      if (current == null || typeof current !== 'object' || !(segment in current)) return null
      current = current[segment]
    }
    return current
  }

  function commandPreviewScalar(value) {
    if (value == null) return ''
    if (typeof value === 'string') return value
    if (typeof value === 'number' || typeof value === 'boolean') return String(value)
    return JSON.stringify(value)
  }

  function keyCommandItems() {
    return mergedCompletionItems
      .filter((item) => item.kind === 'reference')
      .map((item) => {
        const ref = parseSourceRef(item.label || item.value)
        return commandItem(`key:${ref.table}:${ref.key}`, 'Keys', ref.key || item.label, {
          description: ref.table ? `${ref.table}#${ref.key}` : item.label,
          preview: item.preview || '',
          keywords: `workspace object key row string reference ref ${item.label || ''} ${item.value || ''} ${item.preview || ''}`,
          disabled: !workspace || !ref.table || !ref.key,
          run: () => openNavigationLocation({ table: ref.table, key: ref.key, language: selectedLanguage }, true)
        })
      })
  }

  function completionCommandItems() {
    return mergedCompletionItems
      .filter((item) => item.kind === 'reference' || item.kind === 'json')
      .map((item) => commandItem(`completion:${item.kind}:${item.label}`, item.kind === 'json' ? 'JSON References' : 'References', item.label, {
        description: item.preview || item.value,
        preview: item.preview || '',
        keywords: `workspace object ${item.kind} ref reference json key path ${item.value || ''}`,
        disabled: !workspace,
        run: () => openCompletionCommand(item)
      }))
  }

  function jsonFileCommandItems() {
    return jsonFiles.map((file) => commandItem(`json-file:${file.key}`, 'JSON Files', file.key, {
      description: file.path || '',
      keywords: 'workspace object json reference file ref',
      disabled: !workspace,
      run: () => openJsonFileCommand(file)
    }))
  }

  function spriteCommandItems() {
    return spritesWithUrls.map((sprite) => commandItem(`sprite:${sprite.name}`, 'Sprites', sprite.name, {
      description: `${sprite.sheet_path || sprite.image_path || ''} ${sprite.width || 0}x${sprite.height || 0}`.trim(),
      keywords: 'workspace object sprite icon image atlas',
      disabled: !workspace,
      run: () => openSpriteReference(sprite.name)
    }))
  }

  function styleCommandItems() {
    return allStyles.map((item) => commandItem(`style:${item.name}`, 'Styles', item.name, {
      keywords: `workspace object style color text ${styleConfigText(item.config)}`,
      disabled: !workspace,
      run: () => openStyleReference({ type: 'style', name: item.name })
    }))
  }

  async function warmCommandPaletteAssets(category = commandPaletteCategory, queryText = commandPaletteQuery) {
    if (!workspace) return
    const terms = searchTerms(queryText)
    try {
      if (category === 'json' || terms.includes('json')) void ensureJsonFiles()
      if (category === 'sprites' || terms.includes('sprite') || terms.includes('icon')) void ensureSpriteCatalog()
    } catch (error) {
      log = String(error)
    }
  }

  function recentWorkspaceName(path) {
    return path.split(/[\\/]/).filter(Boolean).pop() || path
  }

  async function openSettingsCategory(category) {
    await switchTab('settings')
    settingsCategory = category
    recordNavigationHistory({ tab: 'settings' })
  }

  async function openCompletionCommand(item) {
    if (item.kind === 'reference') {
      const ref = parseSourceRef(item.label || item.value)
      await openNavigationLocation({ table: ref.table, key: ref.key, language: selectedLanguage }, true)
      return
    }
    const parsed = parseJsonCompletionItem(item)
    await openJsonReference(parsed)
  }

  function parseJsonCompletionItem(item) {
    const raw = (item.value || item.label || '').trim()
    const body = raw
      .replace(/^\[(?:json|j)\./, '')
      .replace(/\]$/, '')
    const normalized = normalizeJsonReferencePath(body || item.label || '')
    const parts = normalized.split('.').filter(Boolean)
    return { type: 'json', file: parts[0] || '', path: parts.slice(1) }
  }

  async function openJsonFileCommand(file) {
    tab = 'json'
    selectJsonFile(file, [], true)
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
    if (!workspaceMutationAvailable()) return
    const tableKey = contextMenu?.table || selectedTable
    if (!row || !workspace || !tableKey) return
    const newKey = window.prompt('Duplicate key as', uniqueDuplicateKey(row.key))
    closeContextMenu()
    if (!newKey?.trim()) return
    await run(async () => {
      const backup = await invoke('duplicate_row', {
        path: workspace,
        table: tableKey,
        key: row.key,
        newKey: newKey.trim()
      })
      rememberReferenceCompletion(tableKey, newKey.trim(), row.target || row.source || row.format || '')
      invalidateCompletionItems()
      await loadRows()
      await openNavigationLocation({ table: tableKey, key: newKey.trim(), language: selectedLanguage }, true)
      await refreshUndoState()
      log = `Duplicated ${row.key} to ${newKey.trim()}. Backup: ${backup}`
    })
  }

  async function selectRowFromMenu(row = contextMenu?.row) {
    const tableKey = contextMenu?.table || selectedTable
    closeContextMenu()
    if (!row || !tableKey) return
    await openNavigationLocation({ table: tableKey, key: row.key, language: selectedLanguage }, true)
  }

  async function inspectRowReferencesFromMenu(row = contextMenu?.row) {
    const tableKey = contextMenu?.table || selectedTable
    closeContextMenu()
    if (!row || !tableKey) return
    await loadReferenceDetails({ table: tableKey, key: row.key })
    tab = 'references'
    log = `References for ${tableKey}#${row.key}`
  }

  async function copyTextFromMenu(text, label = 'Copied') {
    closeContextMenu()
    if (!text) return
    try {
      if (!navigator.clipboard?.writeText) throw new Error('Clipboard API is not available')
      await navigator.clipboard.writeText(text)
      log = label
    } catch (error) {
      log = `Clipboard unavailable: ${String(error)}`
    }
  }

  function createAliasFromMenu(row = contextMenu?.row) {
    const tableKey = contextMenu?.table || selectedTable
    closeContextMenu()
    if (!row || !tableKey) return
    const value = `[${tableKey}#${row.key}]`
    const shortcut = appendReferenceAlias(value, row.key)
    tab = 'settings'
    settingsCategory = 'aliases'
    recordNavigationHistory({ tab: 'settings' })
    log = `Added @${shortcut} for ${value}. Save aliases when ready.`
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
    const tableKey = contextMenu?.table || selectedTable
    closeContextMenu()
    if (!row || !tableKey) return
    await openNavigationLocation({ table: tableKey, key: row.key, language: selectedLanguage }, true)
    await startEditRow()
  }

  async function deleteRowFromMenu(row = contextMenu?.row) {
    const tableKey = contextMenu?.table || selectedTable
    closeContextMenu()
    if (!row || !tableKey) return
    await openNavigationLocation({ table: tableKey, key: row.key, language: selectedLanguage }, true)
    await deleteSelectedRow()
  }

  async function selectTableFromMenu(table = contextMenu?.table) {
    closeContextMenu()
    if (!table) return
    await openNavigationLocation({ table: table.key }, true)
  }

  async function createKeyInTableFromMenu(table = contextMenu?.table) {
    if (!workspaceMutationAvailable()) return
    closeContextMenu()
    if (!table) return
    await openNavigationLocation({ table: table.key }, true)
    await startCreateKey()
  }

  async function editRowFromGrid(row) {
    await chooseRow(row)
    await startEditRow()
  }

  async function refreshPreview(language = activeRenderLanguage) {
    if (!selectedRow) return
    const active = tables.find((table) => table.key === selectedTable)
    const tableForPreview = previewTableKeyForStylize(stylizedPreviewEnabled, active) || selectedTable
    const request = {
      path: workspace,
      table: tableForPreview,
      key: selectedRow.key,
      language,
      draft: isFormatTable || language === selectedLanguage ? draftValue : null
    }
    try {
      preview = await invoke('preview_row', request)
    } catch (err) {
      if (tableForPreview === selectedTable) throw err
      preview = await invoke('preview_row', { ...request, table: selectedTable })
    }
  }

  async function setRenderLanguage(language) {
    renderLanguage = language
    await refreshPreview(language)
  }

  async function setComposerRenderLanguage(language) {
    if (composerMode === 'row' && !isFormatTable && selectedRow) {
      if (language === activeComposerRenderLanguage) return
      composerLanguageValues = {
        ...composerLanguageValues,
        [activeComposerRenderLanguage]: valueToCreate()
      }
      const nextValue = composerLanguageValues[language] ?? selectedRow.values?.[language] ?? ''
      await resetComposer('', draftId, nextValue, language)
      return
    }
    composerRenderLanguage = language
  }

  async function setSelectedLanguage(language) {
    selectedLanguage = language
    renderLanguage = language
    await loadRows({ keepSelection: true })
  }

  async function refreshRowRefs() {
    if (!selectedRow) return
    rowRefs = await invoke('key_refs', {
      path: workspace,
      table: selectedTable,
      key: selectedRow.key
    })
    referenceFocus = { table: selectedTable, key: selectedRow.key }
  }

  async function analyzeRefs() {
    await run(async () => {
      if (selectedTable && selectedRow?.key) {
        await loadReferenceDetails({ table: selectedTable, key: selectedRow.key }, false)
      } else if (referenceFocus) {
        await loadReferenceDetails(referenceFocus, false)
      }
      tab = 'references'
      recordNavigationHistory({ tab: 'references' })
      log = rowRefs ? `References for ${rowRefs.key}` : 'Choose a key to inspect references'
    })
  }

  async function loadReferenceDetails(ref, record = true) {
    if (!workspace || !ref?.table || !ref?.key) return
    rowRefs = await invoke('key_refs', {
      path: workspace,
      table: ref.table,
      key: ref.key
    })
    referenceFocus = { table: ref.table, key: ref.key }
    referenceKeyInput = `${ref.table}#${ref.key}`
    referenceKeyOpen = false
    if (record) recordNavigationHistory({ tab: 'references', table: ref.table, key: ref.key, language: selectedLanguage })
  }

  async function validate() {
    await run(async () => {
      const report = await invoke('validate_workspace', { path: workspace })
      state = { ...state, validation: report }
      tab = 'issues'
      recordNavigationHistory({ tab: 'issues' })
      log = `Validation: ${filterIssues(report.diagnostics, '').length} issue(s)`
    })
  }

  async function refreshValidationBadge(pathToValidate = workspace) {
    if (!pathToValidate) return
    try {
      const report = await invoke('validate_workspace', { path: pathToValidate })
      if (workspace === pathToValidate && state) {
        state = { ...state, validation: report }
      }
    } catch (error) {
      if (workspace === pathToValidate) {
        log = String(error)
      }
    }
  }

  async function generate(ignoreErrors = false) {
    if (!workspaceMutationAvailable()) return
    const shouldIgnoreErrors = ignoreErrors === true
    await run(async () => {
      const result = await invoke('generate_workspace', { path: workspace, ignoreErrors: shouldIgnoreErrors })
      const generatedFiles = result.generated_files || []
      const linkCount = generatedFiles.filter((file) => file.kind === 'link_manifest').length
      const csharpCount = generatedFiles.filter((file) => file.kind === 'link_csharp').length
      const localizationCount = generatedFiles.filter((file) => file.kind === 'localization').length
      const characterSetCount = generatedFiles.filter((file) => file.kind === 'character_set').length
      const dynamicMetadataCount = generatedFiles.filter((file) => file.kind === 'dynamic_additional_file').length
      const warningText = result.warnings?.length ? ` ${result.warnings.length} warning(s).` : ''
      log = `Generated ${localizationCount} localization file(s), ${characterSetCount} character-set file(s), ${linkCount} link manifest(s), ${csharpCount} C# link file(s), and ${dynamicMetadataCount} dynamic metadata file(s).${warningText}`
      if (shouldIgnoreErrors) {
        const report = await invoke('validate_workspace', { path: workspace })
        state = { ...state, validation: report }
      }
    })
  }

  async function updateDynamicKeys(keys, isDynamic) {
    const uniqueKeys = [...new Set((keys || []).filter(Boolean))]
    if (!workspace || !selectedTable || !uniqueKeys.length || !canEditStructure || busy) return false
    let succeeded = false
    await run(async () => {
      const changed = await invoke('set_dynamic_keys', {
        path: workspace,
        table: selectedTable,
        keys: uniqueKeys,
        isDynamic
      })
      await loadRows({ keepSelection: true, selectionKey: selectedRow?.key || '' })
      await refreshUndoState()
      const action = isDynamic ? 'Marked' : 'Unmarked'
      log = changed
        ? `${action} ${changed} key${changed === 1 ? '' : 's'} for dynamic localization.`
        : `${uniqueKeys.length === 1 ? 'This key is' : 'These keys are'} already ${isDynamic ? 'marked' : 'unmarked'}.`
      succeeded = true
    })
    return succeeded
  }

  async function setSelectedRowDynamic(event) {
    const checkbox = event.currentTarget
    const key = selectedRow?.key
    const nextValue = checkbox.checked
    if (!key || !canEditStructure || busy) {
      checkbox.checked = !!selectedRow?.is_dynamic
      return
    }
    await updateDynamicKeys([key], nextValue)
    checkbox.checked = !!selectedRow?.is_dynamic
  }

  async function setSelectedRowsDynamic(isDynamic) {
    await updateDynamicKeys(selectedStringRows.map((row) => row.key), isDynamic)
  }

  async function updateLinkKeys(keys, isLink) {
    const uniqueKeys = [...new Set((keys || []).filter(Boolean))]
    if (!workspace || !selectedTable || !activeTable?.is_linkable || !uniqueKeys.length || !canEditStructure || busy) return false
    let succeeded = false
    await run(async () => {
      const changed = await invoke('set_link_keys', {
        path: workspace,
        table: selectedTable,
        keys: uniqueKeys,
        isLink
      })
      await loadRows({ keepSelection: true, selectionKey: selectedRow?.key || '' })
      await refreshUndoState()
      const action = isLink ? 'Included' : 'Excluded'
      log = changed
        ? `${action} ${changed} key${changed === 1 ? '' : 's'} ${isLink ? 'as' : 'from'} generated link targets.`
        : `${uniqueKeys.length === 1 ? 'This key is' : 'These keys are'} already ${isLink ? 'included' : 'excluded'}.`
      succeeded = true
    })
    return succeeded
  }

  async function setSelectedRowLink(event) {
    const checkbox = event.currentTarget
    const key = selectedRow?.key
    const nextValue = checkbox.checked
    if (!key || !activeTable?.is_linkable || !canEditStructure || busy) {
      checkbox.checked = !!selectedRow?.is_link
      return
    }
    await updateLinkKeys([key], nextValue)
    checkbox.checked = !!selectedRow?.is_link
  }

  async function setSelectedRowsDynamicFromCheckbox(event) {
    const checkbox = event.currentTarget
    const nextValue = selectedDynamicState.nextValue
    checkbox.indeterminate = false
    checkbox.checked = nextValue
    await setSelectedRowsDynamic(nextValue)
  }

  async function setSelectedRowsLinkFromCheckbox(event) {
    const checkbox = event.currentTarget
    const nextValue = selectedLinkState.nextValue
    checkbox.indeterminate = false
    checkbox.checked = nextValue
    await updateLinkKeys(selectedStringRows.map((row) => row.key), nextValue)
  }

  async function saveWorkflow() {
    if (!selectedRow || !workspaceMutationAvailable()) return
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
    savedWorkflow = { status, comment, context }
    log = `Saved workflow for ${selectedRow.key}`
  }

  async function saveTranslation({ language = selectedLanguage, value = draftValue } = {}) {
    if (!selectedRow || !workspaceMutationAvailable()) return
    await run(async () => {
      const rowKey = selectedRow.key
      const savedKey = draftKey
      let backup
      try {
        backup = isFormatTable
          ? await invoke('update_format_row', {
              path: workspace,
              table: selectedTable,
              key: rowKey,
              newKey: savedKey,
              value
            })
          : await invoke('update_translator_cell', {
              path: workspace,
              table: selectedTable,
              key: rowKey,
              newKey: savedKey,
              id: draftId,
              language,
              value
            })
      } catch (error) {
        const detail = String(error).replace(/^Error:\s*/i, '')
        const location = `${selectedTable}#${rowKey}${isFormatTable ? '' : ` (${language})`}`
        if (/key .*not found/i.test(detail)) {
          await loadRows({ keepSelection: true, selectionKey: rowKey })
          if (!rows.some((row) => row.key === rowKey)) {
            selectedRow = null
            preview = null
            rowRefs = null
          }
          throw new Error(`Could not save ${location}: that key no longer exists in the current workspace. The row list was refreshed; select the current key and try again.`)
        }
        throw new Error(`Could not save ${location}: ${detail}`)
      }
      if (rowKey !== savedKey) {
        forgetReferenceCompletion(selectedTable, rowKey)
        if (query.trim() === rowKey) query = savedKey
      }
      rememberReferenceCompletion(selectedTable, savedKey, value)
      invalidateCompletionItems()
      const selectionRestored = await loadRows({ keepSelection: true, selectionKey: savedKey })
      await refreshUndoState()
      log = selectionRestored
        ? `Saved ${savedKey}. Backup: ${backup}`
        : `Saved ${savedKey}, but the refreshed row is no longer available in ${selectedTable}.`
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
    if (!workspaceMutationAvailable()) return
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
    if (!workspaceMutationAvailable()) return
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

  async function refreshChanges(options = {}) {
    if (!workspace) return
    tab = 'changes'
    await run(async () => {
      const summary = await invoke('changes_summary', {
        path: workspace,
        selectedRelease: selectedRelease || null
      })
      applyChangesSummary(summary)
      if (!staleState.initialized && !workspaceWritesLocked) {
        await invoke('history_init', { path: workspace })
        const initializedSummary = await invoke('changes_summary', {
          path: workspace,
          selectedRelease: selectedRelease || null
        })
        applyChangesSummary(initializedSummary)
      }
      const drafts = await invoke('ai_drafts', { path: workspace })
      aiDrafts = drafts.drafts || []
      if (selectedRelease && !releases.some((release) => release.version === selectedRelease)) {
        selectedRelease = releases[releases.length - 1]?.version || ''
      }
      releaseDiffResult = changesSummary
      selectedDiffRow = changesSummary.rows?.[0] || null
      changeRowDetails = {}
      changeRowValues = {}
      lastHydratedChangeKey = ''
      scheduleChangeRowHydration(visibleChangeRows)
      if (selectedDiffRow) await refreshKeyHistoryFor(selectedDiffRow.table, selectedDiffRow.key)
      else keyHistoryState = null
      await refreshUndoState()
      if (options.record !== false) recordNavigationHistory({ tab: 'changes' })
      log = `Changes: ${changesSummary.stale || 0} stale, ${changesSummary.missing || 0} missing`
    })
  }

  async function initHistory() {
    if (!workspace) return
    await run(async () => {
      const result = await invoke('history_init', { path: workspace })
      await refreshChanges({ record: false })
      log = `${result.existed ? 'Loaded' : 'Initialized'} history for ${result.entries} key(s).`
    })
  }

  async function updateScannedBaseline() {
    if (!workspace) return
    await run(async () => {
      const result = await invoke('changes_reconcile', {
        path: workspace,
        mode: 'all_current',
        cells: []
      })
      selectedRelease = ''
      changesMode = 'attention'
      selectedAiCellIds = {}
      changeRowValues = {}
      lastHydratedChangeKey = ''
      await refreshChanges({ record: false, preserveRelease: true })
      log = result.skipped_ambiguous
        ? `Updated scanned baseline for ${result.updated_cells} cell(s). ${result.skipped_ambiguous} ambiguous cell(s) still need review.`
        : `Updated scanned baseline for ${result.updated_cells} cell(s).`
    })
  }

  async function markSelectedCurrent() {
    if (!workspace || !selectedBaselineCells.length) return
    await run(async () => {
      const result = await invoke('changes_reconcile', {
        path: workspace,
        mode: 'mark_current',
        cells: selectedBaselineCells.map((cell) => ({
          table: cell.table,
          key: cell.key,
          language: cell.language
        }))
      })
      selectedRelease = ''
      changesMode = 'attention'
      selectedBaselineCellIds = {}
      changeRowValues = {}
      lastHydratedChangeKey = ''
      await refreshChanges({ record: false, preserveRelease: true })
      log = `Updated scanned baseline for ${result.updated_cells} selected cell(s).`
    })
  }

  async function updateBaselineCell(row, language) {
    if (!workspace || !row?.table || !row?.key || !language) return
    await run(async () => {
      const result = await invoke('changes_reconcile', {
        path: workspace,
        mode: 'mark_current',
        cells: [{ table: row.table, key: row.key, language }]
      })
      selectedRelease = ''
      selectedBaselineCellIds = {}
      changeRowValues = {}
      lastHydratedChangeKey = ''
      await refreshChanges({ record: false, preserveRelease: true })
      log = `Updated scanned baseline for ${result.updated_cells} cell(s).`
    })
  }

  async function createReleaseFromUi() {
    if (!workspaceMutationAvailable()) return
    if (!workspace || !releaseVersion.trim()) return
    await run(async () => {
      const result = await invoke('create_release', {
        path: workspace,
        version: releaseVersion.trim(),
        note: releaseNote
      })
      if (updateScanAfterPublish) {
        await invoke('changes_reconcile', {
          path: workspace,
          mode: 'all_current',
          cells: []
        })
      }
      releaseVersion = result.suggested_next_patch
      releaseNote = ''
      selectedRelease = result.version
      publishModalOpen = false
      await refreshChanges({ record: false })
      log = updateScanAfterPublish
        ? `Created release ${result.version} and updated the scanned baseline.`
        : `Created release ${result.version}.`
    })
  }

  function openPublishModal() {
    if (!workspaceMutationAvailable()) return
    if (!releaseVersion && releases.length) {
      const latest = releases[releases.length - 1]?.version || '0.0.0'
      const parts = latest.split('.').map((part) => Number.parseInt(part, 10) || 0)
      releaseVersion = `${parts[0] || 0}.${parts[1] || 0}.${(parts[2] || 0) + 1}`
    } else if (!releaseVersion) {
      releaseVersion = '1.0.0'
    }
    publishModalOpen = true
  }

  async function selectRelease(version) {
    selectedRelease = version
    if (!version && changesMode === 'release') changesMode = 'attention'
    if (!workspace) return
    await run(async () => {
      changesSummary = await invoke('changes_summary', {
        path: workspace,
        selectedRelease: version || null
      })
      staleState = {
        initialized: !!changesSummary.history_initialized,
        stale: changesSummary.stale_cells || [],
        missing: changesSummary.missing_cells || [],
        up_to_date: 0
      }
      releaseDiffResult = changesSummary
      releases = changesSummary.releases || releases
      selectedDiffRow = changesSummary.rows?.[0] || null
      changeRowDetails = {}
      changeRowValues = {}
      lastHydratedChangeKey = ''
      scheduleChangeRowHydration(visibleChangeRows)
      if (selectedDiffRow) await refreshKeyHistoryFor(selectedDiffRow.table, selectedDiffRow.key)
      else keyHistoryState = null
      log = version
        ? `Diff ${version}: ${changesSummary.rows_changed} row(s).`
        : `Changes: ${changesSummary.rows_changed} row(s).`
    })
  }

  async function loadChangeRowDetails(items) {
    if (!workspace) return
    const unique = []
    const seen = new Set()
    for (const item of items || []) {
      const key = changeKeyId(item)
      if (!item?.table || !item?.key || seen.has(key)) continue
      seen.add(key)
      unique.push({ table: item.table, key: item.key })
    }
    const next = {}
    const results = await invoke('get_rows', {
      path: workspace,
      items: unique.slice(0, 400)
    })
    for (const result of results || []) {
      next[changeKeyId(result)] = result.row || null
    }
    changeRowDetails = next
  }

  async function refreshKeyHistory() {
    if (!workspace || !selectedRow) return
    await refreshKeyHistoryFor(selectedTable, selectedRow.key)
  }

  async function refreshKeyHistoryFor(table, key) {
    if (!workspace || !table || !key) return
    keyHistoryState = await invoke('key_history', { path: workspace, table, key })
  }

  async function refreshReviewActivity() {
    await Promise.all([
      refreshUndoState(),
      activeDiffRow ? refreshKeyHistoryFor(activeDiffRow.table, activeDiffRow.key) : Promise.resolve()
    ])
  }

  function upsertAiDraft(draft) {
    if (!draft?.draft_id) return
    const existingIndex = aiDrafts.findIndex((item) => item.draft_id === draft.draft_id)
    aiDrafts = existingIndex === -1
      ? [draft, ...aiDrafts]
      : aiDrafts.map((item, index) => index === existingIndex ? draft : item)
  }

  async function generateAiDraft() {
    if (!workspaceMutationAvailable()) return
    if (!workspace || !selectedRow || isFormatTable) return
    const existing = new Set(pendingAiDrafts.map((draft) => cellKey(draft.table, draft.key, draft.language)))
    const targetLanguages = (activeTable?.languages || state?.languages || [])
      .filter((language) => language && language !== sourceLanguage)
    const cells = targetLanguages
      .filter((language) => !existing.has(cellKey(selectedTable, selectedRow.key, language)))
      .map((language) => ({ table: selectedTable, key: selectedRow.key, language }))
    if (!cells.length) {
      log = targetLanguages.length
        ? `Pending AI drafts already exist for every target language of ${selectedRow.key}.`
        : `No target languages are available for ${selectedRow.key}.`
      return
    }
    await runAi(
      `Generating ${cells.length} draft${cells.length === 1 ? '' : 's'} for ${selectedRow.key}`,
      `Lokate is translating every remaining target language and validating the structured responses.`,
      async () => {
        const result = await invoke('ai_suggest_batch', {
          path: workspace,
          cells,
          model: effectiveAiModel()
        })
        const drafts = result?.drafts || []
        for (const draft of drafts) upsertAiDraft(draft)
        activeAiDraft = drafts.find((draft) => draft.language === selectedLanguage) || drafts[0] || null
        recordTokenUsages(`AI drafts ${selectedRow.key} (${drafts.length})`, effectiveAiModel(), result?.token_usages || [])
        selectedAiDraftIds = Object.fromEntries(drafts.map((draft) => [draft.draft_id, true]))
        log = `Created ${drafts.length} AI draft(s) for ${selectedRow.key}. They are ready in Review.`
      }
    )
  }

  async function generateAiForChangedStale() {
    await generateAiForCells(staleChangedCells, 'changed stale')
  }

  async function generateAiForSelectedCells() {
    await generateAiForCells(selectedAiCells, 'selected')
  }

  async function generateAiForCells(candidateCells, label) {
    if (!workspaceMutationAvailable()) return
    if (!workspace) return
    const existing = new Set(pendingAiDrafts.map((draft) => `${draft.table}#${draft.key}#${draft.language}`))
    const cells = (candidateCells || []).filter((cell) => !existing.has(`${cell.table}#${cell.key}#${cell.language}`))
    if (!cells.length) {
      log = `No ${label} grid cells need AI drafts.`
      return
    }
    await runAi(
      `Generating ${cells.length} AI draft${cells.length === 1 ? '' : 's'}`,
      `Lokate is processing the ${label} localization cells in batches. Larger selections can take a little longer.`,
      async () => {
        log = `Requesting ${cells.length} ${label} AI draft(s) with ${effectiveAiModel()}.`
        const result = await invoke('ai_suggest_batch', {
          path: workspace,
          cells: cells.map((cell) => ({
            table: cell.table,
            key: cell.key,
            language: cell.language
          })),
          model: effectiveAiModel()
        })
        const drafts = result?.drafts || []
        recordTokenUsages(`${label} AI drafts (${drafts.length})`, effectiveAiModel(), result?.token_usages || [])
        await refreshChanges({ record: false })
        selectedAiCellIds = {}
        selectedAiDraftIds = Object.fromEntries((drafts || []).map((draft) => [draft.draft_id, true]))
        log = `Created ${drafts.length} AI draft(s). Review the selected cells, then keep selected or keep everything.`
      }
    )
  }

  function effectiveAiModel() {
    return aiModel || selectedProviderModel() || 'gpt-5.4-mini'
  }

  function selectedProviderModel() {
    return appSettings.ai_provider === 'chatgpt_subscription'
      ? appSettings.chatgpt_model
      : appSettings.openai_model
  }

  function formatTokenCount(value) {
    const count = Number(value || 0)
    if (!Number.isFinite(count) || count <= 0) return '0'
    if (count >= 1000000) return `${(count / 1000000).toFixed(2)}m`
    if (count >= 1000) return `${(count / 1000).toFixed(1)}k`
    return `${count}`
  }

  function draftConfidenceLabel(draft) {
    const confidence = Number(draft?.suggestion?.confidence)
    if (!Number.isFinite(confidence) || confidence <= 0) return 'confidence -'
    return `confidence ${Math.round(confidence * 100)}%`
  }

  function tokenUsageSummary(usage) {
    if (!usage) return 'tokens -'
    const shared = Number(usage.request_items || 1)
    const parts = [
      `${formatTokenCount(usage.total_tokens)} total`,
      `${formatTokenCount(usage.input_tokens)} in`,
      `${formatTokenCount(usage.output_tokens)} out`
    ]
    if (usage.cached_tokens) parts.push(`${formatTokenCount(usage.cached_tokens)} cached`)
    if (usage.reasoning_tokens) parts.push(`${formatTokenCount(usage.reasoning_tokens)} reasoning`)
    if (shared > 1) parts.push(`shared by ${shared}`)
    return parts.join(' / ')
  }

  function draftTokenLabel(draft) {
    const usage = draft?.token_usage
    return usage ? `tokens ${tokenUsageSummary(usage)}` : 'tokens -'
  }

  function recordTokenUsage(label, model, usage) {
    if (!usage) return
    const entry = {
      id: `${Date.now()}-${Math.random()}`,
      at: new Date().toLocaleTimeString(),
      label,
      model: model || effectiveAiModel(),
      usage
    }
    tokenUsageLog = [entry, ...tokenUsageLog].slice(0, 30)
    pushNotification(`${label}: ${tokenUsageSummary(usage)}`, 'info')
  }

  function recordTokenUsages(label, model, usages) {
    const list = (usages || []).filter(Boolean)
    if (!list.length) return
    if (list.length === 1) {
      recordTokenUsage(label, model, list[0])
      return
    }
    const total = list.reduce((acc, usage) => ({
      input_tokens: acc.input_tokens + Number(usage.input_tokens || 0),
      output_tokens: acc.output_tokens + Number(usage.output_tokens || 0),
      total_tokens: acc.total_tokens + Number(usage.total_tokens || 0),
      cached_tokens: acc.cached_tokens + Number(usage.cached_tokens || 0),
      reasoning_tokens: acc.reasoning_tokens + Number(usage.reasoning_tokens || 0),
      request_items: acc.request_items + Number(usage.request_items || 1)
    }), { input_tokens: 0, output_tokens: 0, total_tokens: 0, cached_tokens: 0, reasoning_tokens: 0, request_items: 0 })
    recordTokenUsage(`${label} (${list.length} API requests)`, model, total)
  }

  async function acceptAiDraft(draft = activeAiDraft || pendingCurrentDrafts[0]) {
    if (!workspaceMutationAvailable()) return
    if (!workspace || !draft) return
    const keepContextOpen = editorContextOpen
    await run(async () => {
      const result = await invoke('ai_accept', { path: workspace, draftId: draft.draft_id })
      activeAiDraft = result.draft
      upsertAiDraft(result.draft)
      await loadRows()
      await chooseRow({ key: result.draft.key })
      if (!keepContextOpen) await refreshChanges({ record: false })
      await refreshUndoState()
      log = `Accepted AI draft for ${result.draft.key}. Backup: ${result.backup}`
    })
  }

  async function keepAiDrafts(drafts) {
    const pending = (drafts || []).filter((draft) => draft?.status === 'pending')
    if (!pending.length) {
      log = 'No pending AI drafts selected.'
      return
    }
    await run(async () => {
      const currentKey = selectedRow?.key
      let accepted = 0
      const failed = []
      await withUndoGroup(`Keep ${pending.length} AI draft(s)`, 'ai_accept_batch', async () => {
        for (const draft of pending) {
          try {
            await invoke('ai_accept', { path: workspace, draftId: draft.draft_id })
            accepted += 1
            log = `Keeping AI drafts: ${accepted}/${pending.length}`
          } catch (error) {
            failed.push(`${draft.table}#${draft.key} ${draft.language}: ${String(error)}`)
          }
        }
      })
      selectedAiDraftIds = {}
      selectedAiCellIds = {}
      if (selectedTable) await loadRows()
      if (currentKey && rows.some((row) => row.key === currentKey)) await chooseRow({ key: currentKey }, { record: false })
      await refreshChanges({ record: false })
      await refreshUndoState()
      log = failed.length
        ? `Kept ${accepted} AI draft(s). ${failed.length} failed: ${failed.slice(0, 3).join(' | ')}`
        : `Kept ${accepted} AI draft(s).`
    })
  }

  function changeKeyId(item) {
    return `${item?.table || ''}#${item?.key || ''}`
  }

  function cellKey(table, key, language) {
    return `${table || ''}#${key || ''}#${language || ''}`
  }

  function baselineCellKey(row, language) {
    return cellKey(row?.table, row?.key, language)
  }

  function buildAiCandidateCells(report, keyIds, source) {
    const cells = [...(report?.stale || []), ...(report?.missing || [])]
    return cells.filter((cell) => {
      if (!cell?.table || !cell?.key || !cell.language || cell.language === source) return false
      return !keyIds.size || keyIds.has(changeKeyId(cell))
    })
  }

  function buildSummaryAiCandidateCells(summary, keyIds, source) {
    if (!summary) return buildAiCandidateCells(staleState, keyIds, source)
    return (summary.ai_candidate_cells || []).filter((cell) => {
      if (!cell?.table || !cell?.key || !cell.language || cell.language === source) return false
      return !keyIds.size || keyIds.has(changeKeyId(cell))
    })
  }

  function buildSelectedBaselineCells(rows, selectedIds) {
    const cells = []
    const selected = selectedIds || {}
    for (const row of rows || []) {
      for (const cell of row.cells || []) {
        const id = baselineCellKey(row, cell.language)
        if (!selected[id]) continue
        cells.push({ table: row.table, key: row.key, language: cell.language })
      }
    }
    return cells
  }

  function isSelectedBaselineCell(row, language) {
    return !!selectedBaselineCellIds[baselineCellKey(row, language)]
  }

  function toggleBaselineCellSelection(row, language, checked = undefined) {
    const id = baselineCellKey(row, language)
    if (!id.trim()) return
    const next = { ...selectedBaselineCellIds }
    const shouldSelect = checked ?? !next[id]
    if (shouldSelect) next[id] = true
    else delete next[id]
    selectedBaselineCellIds = next
  }

  function filterChangeRows(rows, mode, hasRelease, statusFilter = 'all') {
    const list = rows || []
    const byStatus = (row) => {
      if (statusFilter === 'all') return true
      const cells = row.cells || []
      const rowStatus = String(row.status || '').toLocaleLowerCase()
      if (statusFilter === 'stale') return rowStatus.includes('stale') || cells.some((cell) => cell.stale || cell.reason === 'stale_source')
      if (statusFilter === 'missing') return rowStatus.includes('missing') || cells.some((cell) => cell.missing || cell.reason === 'missing_translation')
      if (statusFilter === 'changed') return cells.some((cell) => cell.changed)
      if (statusFilter === 'external') return cells.some((cell) => cell.external)
      if (statusFilter === 'ambiguous') return cells.some((cell) => cell.ambiguous)
      return true
    }
    const statusRows = list.filter(byStatus)
    if (mode === 'release') {
      return hasRelease ? statusRows.filter((row) => (row.cells || []).some((cell) => cell.changed)) : statusRows
    }
    if (mode === 'changed') {
      return statusRows.filter((row) => (row.cells || []).some((cell) => cell.changed || cell.external))
    }
    return statusRows.filter((row) => (row.cells || []).some((cell) => cell.ai_candidate || cell.ai_draft || cell.stale || cell.missing || cell.ambiguous))
  }

  function mergePendingDraftRows(rows, drafts, languageOrder) {
    const merged = new Map()
    for (const row of rows || []) {
      merged.set(changeKeyId(row), {
        ...row,
        cells: (row.cells || []).map((cell) => ({ ...cell }))
      })
    }
    for (const draft of drafts || []) {
      const id = changeKeyId(draft)
      let row = merged.get(id)
      if (!row) {
        row = {
          table: draft.table,
          key: draft.key,
          entry_uid: draft.entry_uid || '',
          status: 'ai_draft',
          cells: (languageOrder || []).map((language) => ({
            language,
            old_value: '',
            new_value: '',
            old_hash: '',
            new_hash: '',
            changed: false,
            ai_draft: false,
            diff: []
          }))
        }
        merged.set(id, row)
      }
      let cell = row.cells.find((item) => item.language === draft.language)
      if (!cell) {
        cell = {
          language: draft.language,
          old_value: '',
          new_value: '',
          old_hash: '',
          new_hash: '',
          changed: false,
          diff: []
        }
        row.cells.push(cell)
      }
      cell.ai_draft = true
    }
    return [...merged.values()].sort((a, b) => changeKeyId(a).localeCompare(changeKeyId(b), undefined, { numeric: true, sensitivity: 'base' }))
  }

  function hydratedCell(row, cell) {
    const values = changeRowValues[changeKeyId(row)]?.[cell.language]
    if (!values) return cell
    return {
      ...cell,
      old_value: values.old_value,
      new_value: values.new_value
    }
  }

  function scheduleChangeRowHydration(rowsToHydrate) {
    if (!workspace || !changesActive || !rowsToHydrate?.length) return
    const requests = rowsToHydrate.map((row) => ({
      table: row.table,
      key: row.key,
      entry_uid: row.entry_uid || ''
    }))
    const requestKey = `${selectedRelease || ''}|${requests.map((row) => row.entry_uid || `${row.table}#${row.key}`).join('|')}`
    if (requestKey === lastHydratedChangeKey) return
    lastHydratedChangeKey = requestKey
    clearTimeout(changeValueHydrationTimer)
    changeValueHydrationTimer = setTimeout(() => {
      hydrateChangeRowValues(requests, requestKey)
    }, 80)
  }

  async function hydrateChangeRowValues(requests, requestKey) {
    if (!workspace || !requests?.length) return
    const token = ++changeValueHydrationToken
    try {
      const result = await invoke('changes_row_values', {
        path: workspace,
        selectedRelease: selectedRelease || null,
        rows: requests
      })
      if (token !== changeValueHydrationToken || requestKey !== lastHydratedChangeKey) return
      const next = { ...changeRowValues }
      for (const row of result?.rows || []) {
        next[changeKeyId(row)] = Object.fromEntries((row.cells || []).map((cell) => [cell.language, cell]))
      }
      changeRowValues = next
    } catch (error) {
      console.warn('changes row hydration failed', error)
    }
  }

  function buildChangeGridRows(diff, report, details, languageOrder) {
    if (diff) return diff.rows || []
    const grouped = new Map()
    for (const [statusName, reportedCells] of [['stale', report?.stale || []], ['missing', report?.missing || []]]) {
      for (const cell of reportedCells) {
        const key = changeKeyId(cell)
        if (!grouped.has(key)) {
          grouped.set(key, {
            table: cell.table,
            key: cell.key,
            entry_uid: cell.entry_uid,
            status: statusName,
            cells: [],
            staleLanguages: new Set(),
            missingLanguages: new Set()
          })
        }
        const row = grouped.get(key)
        if (statusName === 'missing') row.missingLanguages.add(cell.language)
        else row.staleLanguages.add(cell.language)
        row.status = row.staleLanguages.size && row.missingLanguages.size ? 'mixed' : statusName
      }
    }
    const rows = []
    for (const row of grouped.values()) {
      const detail = details[changeKeyId(row)]
      const languages = new Set([...(languageOrder || []), ...(detail?.languages || [])])
      if (!languages.size) {
        for (const cell of [...(report?.stale || []), ...(report?.missing || [])]) {
          if (cell.table === row.table && cell.key === row.key) languages.add(cell.language)
        }
      }
      row.cells = [...languages].map((language) => {
        const reported = [...(report?.stale || []), ...(report?.missing || [])].find(
          (cell) => cell.table === row.table && cell.key === row.key && cell.language === language
        )
        const value = detail?.values?.[language] ?? reported?.current_value ?? ''
        return {
          language,
          old_value: '',
          new_value: value,
          old_hash: '',
          new_hash: '',
          changed: row.staleLanguages.has(language) || row.missingLanguages.has(language),
          stale: row.staleLanguages.has(language),
          missing: row.missingLanguages.has(language),
          diff: []
        }
      })
      rows.push({ ...row, staleLanguages: undefined, missingLanguages: undefined })
    }
    return rows.sort((a, b) => changeKeyId(a).localeCompare(changeKeyId(b), undefined, { numeric: true, sensitivity: 'base' }))
  }

  function changeGridLanguageColumns(gridRows, languageOrder) {
    const seen = new Set()
    const columns = []
    for (const language of languageOrder || []) {
      if (!seen.has(language)) {
        seen.add(language)
        columns.push(language)
      }
    }
    for (const row of gridRows || []) {
      for (const cell of row.cells || []) {
        if (!seen.has(cell.language)) {
          seen.add(cell.language)
          columns.push(cell.language)
        }
      }
    }
    return columns
  }

  function buildDraftByCellMap(drafts) {
    const map = {}
    for (const draft of drafts || []) {
      const key = cellKey(draft.table, draft.key, draft.language)
      if (!map[key]) map[key] = draft
    }
    return map
  }

  function buildStaleCellMap(report) {
    const map = {}
    for (const cell of [...(report?.stale || []), ...(report?.missing || [])]) {
      map[cellKey(cell.table, cell.key, cell.language)] = cell
    }
    return map
  }

  function changeGridCell(row, language) {
    return (row?.cells || []).find((cell) => cell.language === language) || {
      language,
      old_value: '',
      new_value: '',
      old_hash: '',
      new_hash: '',
      changed: false,
      diff: []
    }
  }

  function changeGridDraft(row, language) {
    return pendingDraftByCell[cellKey(row?.table, row?.key, language)]
  }

  function changeGridStaleCell(row, language) {
    return staleCellByKey[cellKey(row?.table, row?.key, language)]
  }

  function changeGridCellText(cell, draft) {
    return draft?.suggestion?.translated_text ?? cell?.new_value ?? cell?.new_preview ?? ''
  }

  function changeGridCurrentValue(cell, draft, staleCell) {
    return draft?.context?.current_target ?? cell?.new_value ?? cell?.new_preview ?? staleCell?.current_value ?? ''
  }

  function isAiCandidateCell(row, language, draft, staleCell) {
    if (draft || !staleCell) return false
    return staleChangedCells.some((cell) => cell.table === row?.table && cell.key === row?.key && cell.language === language)
  }

  function isSelectedAiCell(row, language) {
    return !!selectedAiCellIds[cellKey(row?.table, row?.key, language)]
  }

  function draftsForRow(row) {
    return changedPendingAiDrafts.filter((draft) => draft.table === row?.table && draft.key === row?.key)
  }

  function groupAiDrafts(drafts) {
    const map = new Map()
    for (const draft of drafts || []) {
      const key = changeKeyId(draft)
      if (!map.has(key)) map.set(key, { key, table: draft.table, rowKey: draft.key, drafts: [] })
      map.get(key).drafts.push(draft)
    }
    return [...map.values()].sort((a, b) => a.key.localeCompare(b.key, undefined, { numeric: true, sensitivity: 'base' }))
  }

  function toggleAiDraftSelection(draft, checked) {
    const next = { ...selectedAiDraftIds }
    if (checked) next[draft.draft_id] = true
    else delete next[draft.draft_id]
    selectedAiDraftIds = next
  }

  function setAiDraftSelection(drafts, checked) {
    const next = { ...selectedAiDraftIds }
    for (const draft of drafts || []) {
      if (checked) next[draft.draft_id] = true
      else delete next[draft.draft_id]
    }
    selectedAiDraftIds = next
  }

  function toggleAiCellSelection(row, language, checked = undefined) {
    const id = cellKey(row?.table, row?.key, language)
    if (!id.trim()) return
    const next = { ...selectedAiCellIds }
    const shouldSelect = checked ?? !next[id]
    if (shouldSelect) next[id] = true
    else delete next[id]
    selectedAiCellIds = next
  }

  function clearChangeSelections() {
    selectedAiDraftIds = {}
    selectedAiCellIds = {}
    selectedBaselineCellIds = {}
  }

  function selectChangeGridRow(row) {
    if (!row) return
    selectedDiffRow = row
    refreshKeyHistoryFor(row.table, row.key)
  }

  function handleChangeGridCellClick(row, language, draft) {
    selectChangeGridRow(row)
    const staleCell = changeGridStaleCell(row, language)
    if (!draft && isAiCandidateCell(row, language, draft, staleCell)) {
      toggleAiCellSelection(row, language)
    }
  }

  function handleChangeGridCellKeydown(event, row, language, draft) {
    if (event.key !== 'Enter' && event.key !== ' ') return
    event.preventDefault()
    selectChangeGridRow(row)
    if (draft) {
      toggleAiDraftSelection(draft, !selectedAiDraftIds[draft.draft_id])
      return
    }
    const staleCell = changeGridStaleCell(row, language)
    if (isAiCandidateCell(row, language, draft, staleCell)) {
      toggleAiCellSelection(row, language)
    }
  }

  function beginDraftCellSelection(event, row, draft) {
    if (!draft || draft.status !== 'pending') return
    event.preventDefault()
    event.stopPropagation()
    selectChangeGridRow(row)
    draftSelectionDrag = {
      selecting: !selectedAiDraftIds[draft.draft_id],
      lastDraftId: ''
    }
    applyDraggedDraftSelection(draft.draft_id)
    window.addEventListener('pointermove', handleDraftSelectionMove)
    window.addEventListener('pointerup', endDraftCellSelection, { once: true })
    window.addEventListener('pointercancel', endDraftCellSelection, { once: true })
  }

  function handleDraftSelectionMove(event) {
    if (!draftSelectionDrag) return
    const target = document.elementFromPoint(event.clientX, event.clientY)?.closest?.('[data-draft-id]')
    applyDraggedDraftSelection(target?.dataset?.draftId)
  }

  function applyDraggedDraftSelection(draftId) {
    if (!draftSelectionDrag || !draftId || draftSelectionDrag.lastDraftId === draftId) return
    const draft = changedPendingAiDrafts.find((item) => item.draft_id === draftId)
    if (!draft) return
    draftSelectionDrag.lastDraftId = draftId
    toggleAiDraftSelection(draft, draftSelectionDrag.selecting)
  }

  function endDraftCellSelection() {
    draftSelectionDrag = null
    window.removeEventListener('pointermove', handleDraftSelectionMove)
  }

  async function rejectAiDraft(draft = activeAiDraft || pendingCurrentDrafts[0]) {
    if (!workspaceMutationAvailable()) return
    if (!workspace || !draft) return
    const keepContextOpen = editorContextOpen
    await run(async () => {
      activeAiDraft = await invoke('ai_reject', {
        path: workspace,
        draftId: draft.draft_id,
        note: ''
      })
      upsertAiDraft(activeAiDraft)
      if (!keepContextOpen) await refreshChanges({ record: false })
      log = `Rejected AI draft for ${draft.key}.`
    })
  }

  async function rejectAiDrafts(drafts) {
    if (!workspaceMutationAvailable()) return
    const pending = (drafts || []).filter((draft) => draft?.status === 'pending')
    if (!pending.length) {
      log = 'No pending AI drafts selected.'
      return
    }
    await run(async () => {
      let rejected = 0
      const failed = []
      for (const draft of pending) {
        try {
          await invoke('ai_reject', {
            path: workspace,
            draftId: draft.draft_id,
            note: ''
          })
          rejected += 1
          log = `Discarding AI drafts: ${rejected}/${pending.length}`
        } catch (error) {
          failed.push(`${draft.table}#${draft.key} ${draft.language}: ${String(error)}`)
        }
      }
      selectedAiDraftIds = {}
      await refreshChanges({ record: false })
      log = failed.length
        ? `Discarded ${rejected} AI draft(s). ${failed.length} failed: ${failed.slice(0, 3).join(' | ')}`
        : `Discarded ${rejected} AI draft(s).`
    })
  }

  async function showAiContext() {
    if (!workspace || !selectedRow || isFormatTable) return
    await run(async () => {
      aiContextPreview = await invoke('ai_context_prompt', {
        path: workspace,
        table: selectedTable,
        key: selectedRow.key,
        language: selectedLanguage
      })
      log = `Loaded AI context for ${selectedRow.key}.`
    })
  }

  async function loadAppSettings(options = {}) {
    if (!workspace) return
    appSettings = await invoke('get_app_settings', { path: workspace })
    aiModel = selectedProviderModel() || 'gpt-5.4-mini'
    appSettingsDirty = false
    if (options.refreshProvider !== false) await refreshAiProviderState()
  }

  async function loadAiKnowledge() {
    if (!workspace) return
    glossaryState = await invoke('get_glossary', { path: workspace })
    gameContextText = await invoke('get_game_context', { path: workspace })
    selectedGlossaryTermIds = {}
    glossaryDirty = false
    gameContextDirty = false
  }

  function updateAppSettings(patch) {
    appSettings = { ...appSettings, ...patch }
    if (patch.openai_model !== undefined && appSettings.ai_provider === 'openai_api') {
      aiModel = patch.openai_model
    }
    if (patch.chatgpt_model !== undefined && appSettings.ai_provider === 'chatgpt_subscription') {
      aiModel = patch.chatgpt_model
    }
    appSettingsDirty = true
  }

  async function selectAiProvider(provider) {
    updateAppSettings({ ai_provider: provider })
    aiModel = selectedProviderModel() || ''
    await refreshAiProviderState()
  }

  async function refreshAiProviderState() {
    if (!workspace) return
    if (appSettings.ai_provider === 'chatgpt_subscription') {
      await refreshChatGptAccount()
      if (!chatgptAccount.signed_in) {
        aiModelOptions = appSettings.chatgpt_model
          ? [{ id: appSettings.chatgpt_model, label: `${appSettings.chatgpt_model} (saved)` }]
          : []
        return
      }
    }
    await refreshAiModels()
  }

  async function refreshChatGptAccount() {
    chatgptStatusError = ''
    try {
      chatgptAccount = await invoke('chatgpt_account_status')
    } catch (error) {
      chatgptAccount = { ...chatgptAccount, signed_in: false }
      chatgptStatusError = String(error)
    }
  }

  async function refreshAiModels() {
    if (!workspace || aiModelsLoading) return
    aiModelsLoading = true
    if (appSettings.ai_provider === 'chatgpt_subscription') chatgptStatusError = ''
    try {
      const catalog = await invoke('list_ai_models', {
        path: workspace,
        provider: appSettings.ai_provider
      })
      const models = (catalog?.models || []).map((model) => ({
        id: model.id,
        label: model.display_name || model.id,
        description: model.description || '',
        isDefault: !!model.is_default
      }))
      const savedModel = selectedProviderModel()
      if (savedModel && !models.some((model) => model.id === savedModel)) {
        models.unshift({ id: savedModel, label: `${savedModel} (saved; unavailable)`, description: '', isDefault: false })
      }
      aiModelOptions = models.length ? models : [...fallbackAiModelOptions]
      if (!savedModel) {
        const preferred = models.find((model) => model.isDefault) || models[0]
        if (preferred) {
          const field = appSettings.ai_provider === 'chatgpt_subscription' ? 'chatgpt_model' : 'openai_model'
          updateAppSettings({ [field]: preferred.id })
        }
      }
      aiModel = selectedProviderModel() || aiModelOptions[0]?.id || ''
    } catch (error) {
      chatgptStatusError = String(error)
      const savedModel = selectedProviderModel()
      aiModelOptions = savedModel
        ? [{ id: savedModel, label: `${savedModel} (saved)` }]
        : [...fallbackAiModelOptions]
    } finally {
      aiModelsLoading = false
    }
  }

  async function startChatGptLogin() {
    chatgptStatusError = ''
    await run(async () => {
      await invoke('chatgpt_login_start')
      chatgptLoginPending = true
      chatgptLoginPollAttempt = 0
      log = 'ChatGPT sign-in opened in your browser. Lokate will detect completion automatically.'
      window.setTimeout(pollChatGptLogin, 1500)
    })
  }

  async function pollChatGptLogin() {
    if (!chatgptLoginPending) return
    chatgptLoginPollAttempt += 1
    await refreshChatGptAccount()
    if (chatgptAccount.signed_in) {
      chatgptLoginPending = false
      await refreshAiModels()
      log = `Signed in to ChatGPT${chatgptAccount.email ? ` as ${chatgptAccount.email}` : ''}.`
      pushNotification(log, 'info')
      return
    }
    if (chatgptLoginPollAttempt >= 120) {
      chatgptLoginPending = false
      chatgptStatusError ||= 'Sign-in was not detected. You can refresh the account status or try again.'
      return
    }
    window.setTimeout(pollChatGptLogin, 1500)
  }

  async function signOutChatGpt() {
    await run(async () => {
      chatgptLoginPending = false
      await invoke('chatgpt_logout')
      await refreshChatGptAccount()
      aiModelOptions = appSettings.chatgpt_model
        ? [{ id: appSettings.chatgpt_model, label: `${appSettings.chatgpt_model} (saved)` }]
        : []
      log = 'Signed out of ChatGPT for Lokate.'
    })
  }

  async function saveAppSettings() {
    if (!workspaceMutationAvailable()) return
    if (!workspace) return
    await run(async () => {
      await invoke('save_app_settings', { path: workspace, settings: appSettings })
      await loadAppSettings()
      log = 'Saved app settings.'
    })
  }

  async function openOpenAiApiKeys() {
    if (typeof window !== 'undefined' && !window.__TAURI_INTERNALS__) {
      window.location.assign(openAiApiKeysUrl)
      return
    }
    try {
      await navigator.clipboard?.writeText(openAiApiKeysUrl)
      log = 'OpenAI API keys URL copied. Paste it into your browser.'
    } catch {
      log = openAiApiKeysUrl
    }
  }

  function addGlossaryTerm() {
    glossaryState = {
      terms: [
        ...(glossaryState.terms || []),
        { source: '', meaning: '', notes: '', locked: false, translations: {} }
      ]
    }
    glossaryDirty = true
  }

  function setGlossaryTermSelected(index, selected) {
    const next = { ...selectedGlossaryTermIds }
    if (selected) next[index] = true
    else delete next[index]
    selectedGlossaryTermIds = next
  }

  function clearGlossaryTermSelection() {
    selectedGlossaryTermIds = {}
  }

  function updateGlossaryTerm(index, patch) {
    const terms = [...(glossaryState.terms || [])]
    terms[index] = { ...terms[index], ...patch }
    glossaryState = { ...glossaryState, terms }
    glossaryDirty = true
  }

  function updateGlossaryTranslation(index, language, value) {
    const terms = [...(glossaryState.terms || [])]
    const translations = { ...(terms[index]?.translations || {}), [language]: value }
    terms[index] = { ...terms[index], translations }
    glossaryState = { ...glossaryState, terms }
    glossaryDirty = true
  }

  function deleteGlossaryTerm(index) {
    glossaryState = { ...glossaryState, terms: (glossaryState.terms || []).filter((_, itemIndex) => itemIndex !== index) }
    selectedGlossaryTermIds = {}
    glossaryDirty = true
  }

  function glossaryTermKey(term) {
    return (term?.source || '').trim().toLocaleLowerCase()
  }

  function mergeGlossaryTerms(baseGlossary, aiGlossary) {
    const baseTerms = [...(baseGlossary?.terms || [])]
    const bySource = new Map()
    baseTerms.forEach((term, index) => {
      const key = glossaryTermKey(term)
      if (key && !bySource.has(key)) bySource.set(key, index)
    })

    for (const aiTerm of aiGlossary?.terms || []) {
      const key = glossaryTermKey(aiTerm)
      const index = bySource.get(key)
      const mergedTerm = (current) => ({
        ...current,
        source: current?.source || aiTerm.source || '',
        meaning: aiTerm.meaning || current?.meaning || '',
        notes: aiTerm.notes || current?.notes || '',
        locked: typeof aiTerm.locked === 'boolean' ? aiTerm.locked : !!current?.locked,
        translations: {
          ...(current?.translations || {}),
          ...(aiTerm.translations || {})
        }
      })
      if (index === undefined) {
        bySource.set(key, baseTerms.length)
        baseTerms.push(mergedTerm({ translations: {} }))
      } else {
        baseTerms[index] = mergedTerm(baseTerms[index])
      }
    }

    return { ...baseGlossary, terms: baseTerms }
  }

  async function saveGlossary() {
    if (!workspaceMutationAvailable()) return
    if (!workspace) return
    await run(async () => {
      await invoke('save_glossary', { path: workspace, glossary: glossaryState })
      await loadAiKnowledge()
      await refreshUndoState()
      log = 'Saved glossary.'
    })
  }

  async function aiCreateGlossary() {
    if (!workspace) return
    await runAi(
      'Building the localization glossary',
      'Lokate is analyzing workspace terminology and preparing a reviewable glossary draft.',
      async () => {
        log = `Asking AI to build glossary with ${effectiveAiModel()}.`
        const result = await invoke('ai_generate_glossary', {
          path: workspace,
          glossary: glossaryState,
          model: effectiveAiModel()
        })
        glossaryState = result?.glossary || { terms: [] }
        recordTokenUsage('AI glossary create', effectiveAiModel(), result?.token_usage)
        selectedGlossaryTermIds = {}
        glossaryDirty = true
        log = `AI glossary draft has ${(glossaryState.terms || []).length} term(s). Review, then save glossary.`
      }
    )
  }

  async function aiTranslateGlossary(termIndexes = null) {
    if (!workspace || !(glossaryState.terms || []).length) return
    const selectedSet = Array.isArray(termIndexes) && termIndexes.length ? new Set(termIndexes) : null
    const requestGlossary = selectedSet
      ? { terms: (glossaryState.terms || []).filter((_, index) => selectedSet.has(index)) }
      : glossaryState
    if (!(requestGlossary.terms || []).length) return
    const scopeLabel = selectedSet ? `${requestGlossary.terms.length} selected term(s)` : 'all glossary terms'
    await runAi(
      `Translating ${scopeLabel}`,
      'Lokate is translating terminology across the configured workspace languages.',
      async () => {
        log = `Asking AI to translate ${scopeLabel} with ${effectiveAiModel()}.`
        const result = await invoke('ai_translate_glossary', {
          path: workspace,
          glossary: requestGlossary,
          model: effectiveAiModel()
        })
        const translatedGlossary = result?.glossary || { terms: [] }
        glossaryState = selectedSet ? mergeGlossaryTerms(glossaryState, translatedGlossary) : translatedGlossary
        recordTokenUsage(`AI glossary translate ${scopeLabel}`, effectiveAiModel(), result?.token_usage)
        selectedGlossaryTermIds = {}
        glossaryDirty = true
        log = `AI filled translations for ${scopeLabel}. Review, then save glossary.`
      }
    )
  }

  async function saveGameContext() {
    if (!workspaceMutationAvailable()) return
    if (!workspace) return
    await run(async () => {
      await invoke('save_game_context', { path: workspace, text: gameContextText })
      gameContextDirty = false
      await refreshUndoState()
      log = 'Saved game context.'
    })
  }

  async function aiGenerateGameContext() {
    if (!workspace) return
    await runAi(
      'Generating game context',
      'Lokate is synthesizing the workspace glossary and current context into a reviewable AI draft.',
      async () => {
        log = `Asking AI to draft game context with ${effectiveAiModel()}.`
        const result = await invoke('ai_generate_game_context', {
          path: workspace,
          glossary: glossaryState,
          currentContext: gameContextText,
          model: effectiveAiModel()
        })
        gameContextText = result?.text || ''
        recordTokenUsage('AI game context', effectiveAiModel(), result?.token_usage)
        gameContextDirty = true
        log = 'AI drafted game context. Review, then save context.'
      }
    )
  }

  function updateGameContext(value) {
    gameContextText = value
    gameContextDirty = true
  }

  function tokenChips(value) {
    if (!value) return []
    return value.match(/(\[:.*?:\]|\[j(?:son)?\.[^\]]+\]|\{[^}]+\}|<style(?:\.[^>]+)?>|<\/style>)/g) || []
  }

  function handleInspectorSourceDblClick(event) {
    const input = event.currentTarget
    const position = Math.floor(((input.selectionStart ?? 0) + (input.selectionEnd ?? input.selectionStart ?? 0)) / 2)
    const ref = referenceAtPosition(input.value, position)
    if (ref) openReferenceInInspector(ref)
  }

  function referenceAtPosition(value, position) {
    const text = value || ''
    const asset = assetAtPosition(text, position)
    if (asset?.type === 'json') {
      openJsonReference(asset)
      return
    }
    if (asset?.type === 'sprite') {
      openSpriteReference(asset.name)
      return
    }
    if (asset?.type === 'style') {
      openStyleReference(asset)
      return
    }
    const patterns = [
      /\[:\[([A-Za-z0-9_.-]+)#([^\]\s]+)\]/g,
      /\[([A-Za-z0-9_.-]+)#([^\]\s]+)\]/g,
      /\{([A-Za-z0-9_.-]+)#([^}\s]+)\}/g
    ]
    for (const pattern of patterns) {
      for (const match of text.matchAll(pattern)) {
        const start = match.index ?? 0
        const end = start + match[0].length
        if (position >= start && position <= end) {
          return { table: match[1], key: cleanReferenceKey(match[2]) }
        }
      }
    }
    const raw = rawReferenceAtPosition(text, position)
    return raw ? parseSourceRef(raw) : null
  }

  function assetAtPosition(value, position) {
    for (const match of (value || '').matchAll(/\[(?:json|j)\.([^\]\s]+)\]/g)) {
      const start = match.index ?? 0
      const end = start + match[0].length
      if (position >= start && position <= end) return parseJsonReferenceBody(match[1])
    }
    for (const match of (value || '').matchAll(/<sprite\b[^>]*>/g)) {
      const start = match.index ?? 0
      const end = start + match[0].length
      if (position >= start && position <= end) return { type: 'sprite', name: spriteNameFromAttrs(match[0]) }
    }
    for (const match of (value || '').matchAll(/<(?:(style|stype)(?:\s+[^>]*|[.=][^>]+)?|\/(?:style|stype))>/g)) {
      const start = match.index ?? 0
      const end = start + match[0].length
      if (position >= start && position <= end) {
        const name = styleNameFromTag(match[0])
        if (name) return { type: 'style', name }
      }
    }
    return null
  }

  function styleNameFromTag(tag) {
    if (!tag || tag.startsWith('</')) return ''
    const dot = tag.match(/^<s?type\.([^>\s]+)>/) || tag.match(/^<style\.([^>\s]+)>/)
    if (dot) return dot[1].trim()
    const equals = tag.match(/^<s?type=([^>\s]+)>/) || tag.match(/^<style=([^>\s]+)>/)
    if (equals) return equals[1].replace(/^["']|["']$/g, '').trim()
    const attr = tag.match(/\b(?:name|style)\s*=\s*["']?([^"'\s>]+)["']?/)
    if (attr) return attr[1].trim()
    return activeTable?.style || ''
  }

  function parseJsonReferenceBody(value) {
    const normalized = normalizeJsonReferencePath(value)
    const parts = normalized.split('.').filter(Boolean)
    return { type: 'json', file: parts[0] || '', path: parts.slice(1) }
  }

  function rawReferenceAtPosition(value, position) {
    const left = value.slice(0, position).match(/[A-Za-z0-9_.-]+#[A-Za-z0-9_.-]+$/)?.[0] || ''
    const right = value.slice(position).match(/^[A-Za-z0-9_.-]+/)?.[0] || ''
    const token = `${left}${right}`
    return token.includes('#') ? token : ''
  }

  function cleanReferenceKey(value) {
    return (value || '').replace(/[:\]]+$/, '').trim()
  }

  function hasSourceReferences(value) {
    return /(?:\[(?:json|j)\.|<sprite\b|<(?:style|stype)(?:[.=]|\s|>)|\[[A-Za-z0-9_.-]+#[^\]]+\]|\{[A-Za-z0-9_.-]+#[^}]+\})/.test(value || '')
  }

  function sourcePartTitle(part) {
    if (part.ref) return `Open ${part.ref.table}#${part.ref.key}`
    if (part.asset?.type === 'json') return `Open ${part.asset.file}.${part.asset.path.join('.')}`
    if (part.asset?.type === 'sprite') return `Open sprite ${part.asset.name}`
    if (part.asset?.type === 'style') return `Open style ${part.asset.name}`
    return ''
  }

  function openSourcePart(part) {
    if (part.ref) openReferenceInInspector(part.ref)
    else if (part.asset?.type === 'json') openJsonReference(part.asset)
    else if (part.asset?.type === 'sprite') openSpriteReference(part.asset.name)
    else if (part.asset?.type === 'style') openStyleReference(part.asset)
  }

  function syntaxParts(value) {
    if (!value) return [{ type: 'text', value: '-' }]
    const cacheKey = `${activeTable?.style || ''}\u0001${value}`
    const cached = syntaxPartsCache.get(cacheKey)
    if (cached) return cached
    const parts = syntaxPartsInRange(value, 0, value.length, 0)
    syntaxPartsCache.set(cacheKey, parts)
    if (syntaxPartsCache.size > syntaxPartsCacheLimit) {
      syntaxPartsCache.delete(syntaxPartsCache.keys().next().value)
    }
    return parts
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
          parts.push({ type: syntaxClass('json', depth), value: token, asset: parseJsonReferenceBody(body.replace(/^(json|j)\./, '')) })
          index = bracketEnd + 1
          continue
        }
        if (body.includes('#')) {
          parts.push({ type: syntaxClass('ref', depth), value: token, ref: parseSourceRef(body) })
          index = bracketEnd + 1
          continue
        }
      }

      const braceEnd = value[index] === '{' ? value.indexOf('}', index + 1) : -1
      if (braceEnd > -1 && braceEnd < end) {
        const token = value.slice(index, braceEnd + 1)
        parts.push({ type: syntaxClass(token.includes('#') ? 'ref' : 'placeholder', depth), value: token, ref: token.includes('#') ? parseSourceRef(token.slice(1, -1)) : null })
        index = braceEnd + 1
        continue
      }

      const tagMatch = value.slice(index, end).match(/^<\/?(?:stype|style|color|b|i|size|sprite)(?:\s+[^>]+|[.=][^>]+)?>/)
      if (tagMatch) {
        const tag = tagMatch[0]
        parts.push({
          type: syntaxClass(tag.startsWith('<sprite') ? 'sprite' : 'style', depth),
          value: tag,
          asset: tag.startsWith('<sprite')
            ? { type: 'sprite', name: spriteNameFromAttrs(tag) }
            : /^<(?:style|stype)/.test(tag)
            ? { type: 'style', name: styleNameFromTag(tag) }
            : null
        })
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

  async function startCreateKey() {
    if (!workspaceMutationAvailable()) return
    await ensureCreateTargetTable()
    if (!selectedTable) {
      log = 'Open a workspace with at least one editable table first.'
      return
    }
    creatingKey = true
    composerMode = 'create'
    composerArg = ''
    selectedRow = null
    preview = null
    rowRefs = null
    createTableQuery = selectedTable
    createTablePickerOpen = false
    createTableIndex = 0
    void ensureCompletionItems()
    void ensureSpriteCatalog()
    resetComposer('', '', '')
  }

  function createTargetTables() {
    return tables.filter((table) => canEditStructure || table.is_translator)
  }

  function viewedCreateTargetTable() {
    if (!['editor', 'formats'].includes(tab)) return null
    const visible = selectableTablesForTab(tab)
    return visible.find((table) => table.key === selectedTable && createTargetTables().some((target) => target.key === table.key)) || null
  }

  async function ensureCreateTargetTable() {
    if (!workspace) return
    const targets = createTargetTables()
    if (!targets.length) return
    const viewed = viewedCreateTargetTable()
    if (viewed) {
      if (selectedTable !== viewed.key) await setCreateTargetTable(viewed.key)
      return
    }
    if (targets.some((table) => table.key === selectedTable) && ['editor', 'formats'].includes(tab)) return
    const preferred = targets[0]
    await setCreateTargetTable(preferred.key)
  }

  async function setCreateTargetTable(tableKey) {
    const table = createTargetTables().find((item) => item.key === tableKey)
    if (!workspace || !table) return
    selectedTable = table.key
    createTableQuery = table.key
    createTablePickerOpen = false
    createTableIndex = 0
    selectedLanguage = tableDefaultLanguage(table)
    renderLanguage = table.languages?.includes(renderLanguage) ? renderLanguage : selectedLanguage
    composerRenderLanguage = table.languages?.includes(composerRenderLanguage) ? composerRenderLanguage : selectedLanguage
    selectedRow = null
    draftKey = ''
    draftId = ''
    draftValue = ''
    preview = null
    rowRefs = null
    rows = []
    rowsTable = selectedTable
    rows = await invoke('list_rows', {
      path: workspace,
      table: selectedTable,
      targetLanguage: selectedLanguage
    })
    rowsTable = selectedTable
  }

  function filteredCreateTargetTables(queryText = createTableQuery) {
    const targets = createTargetTables()
    const q = normalizeSearchText(queryText)
    if (!q) return targets
    return fuzzyFilter(
      targets.map((table) => ({
        item: table,
        search: `${table.key} ${table.path || ''} ${table.output || ''} ${table.is_format ? 'format' : 'translator'}`
      })),
      q,
      80
    )
  }

  function handleCreateTableInput(event) {
    createTableQuery = event.currentTarget.value
    createTablePickerOpen = true
    createTableIndex = 0
  }

  function handleCreateTableKeydown(event) {
    if (!createTablePickerOpen && ['ArrowDown', 'ArrowUp'].includes(event.key)) {
      createTablePickerOpen = true
    }
    if (!createTablePickerOpen && event.key !== 'Enter') return
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      createTableIndex = Math.min(createTableIndex + 1, createTableOptions.length - 1)
      keepActiveOptionVisible(event.currentTarget, createTableIndex)
    } else if (event.key === 'ArrowUp') {
      event.preventDefault()
      createTableIndex = Math.max(createTableIndex - 1, 0)
      keepActiveOptionVisible(event.currentTarget, createTableIndex)
    } else if (event.key === 'Enter') {
      event.preventDefault()
      const table = createTableOptions[createTableIndex]
      if (table) setCreateTargetTable(table.key)
    } else if (event.key === 'Escape') {
      event.preventDefault()
      createTablePickerOpen = false
      createTableQuery = selectedTable
    }
  }

  function clampCreateTableIndex(length) {
    if (!length) createTableIndex = 0
    else if (createTableIndex >= length) createTableIndex = length - 1
    else if (createTableIndex < 0) createTableIndex = 0
  }

  async function startEditArg(arg) {
    const previewLanguage = activeComposerRenderLanguage
    composerParent = snapshotComposer()
    creatingKey = true
    composerMode = 'arg'
    composerArg = arg
    void ensureCompletionItems()
    void ensureSpriteCatalog()
    await resetComposer('', '', newArgValues[arg] || '')
    composerRenderLanguage = previewLanguage
  }

  async function startEditRow() {
    if (!selectedRow) return
    creatingKey = true
    composerMode = 'row'
    composerArg = ''
    composerLanguageValues = isFormatTable
      ? {}
      : { ...(selectedRow.values || {}), [selectedLanguage]: draftValue }
    void ensureCompletionItems()
    void ensureSpriteCatalog()
    const editLanguage = isFormatTable ? activeRenderLanguage : activeRenderLanguage || selectedLanguage
    const editValue = isFormatTable
      ? draftValue
      : composerLanguageValues[editLanguage] ?? selectedRow.values?.[editLanguage] ?? ''
    await resetComposer('', draftId, editValue, editLanguage)
  }

  async function resetComposer(key = '', id = '', value = '', previewLanguage = activeRenderLanguage) {
    composerRenderLanguage = previewLanguage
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
    argRenderedValues = {}
    formatGroups = []
    activeFormatGroupId = null
    useManualOverride = false
    composerRenderedText = value || '-'
    const parsedGroups = parseFormatGroups(value)
    if (parsedGroups.length) {
      formatGroups = parsedGroups.map((parsed) => createFormatGroup(parsed))
      activeFormatGroupId = formatGroups[0]?.id ?? null
      await Promise.all(formatGroups.map((group) => hydrateFormatGroupSource(group.id)))
    } else {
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
    if (isFormatTable && !value && !formatGroups.length) addFormatGroup()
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
    const requestedPath = workspace
    const requestedVersion = completionItemsVersion
    const items = await invoke('completion_items', {
      path: requestedPath,
      query: '',
      limit: null
    })
    if (workspace !== requestedPath) return
    if (completionItemsVersion !== requestedVersion) return
    completionItems = items
    completionItemsLoaded = true
  }

  async function loadSpriteCatalog() {
    if (!workspace) return
    const requestedPath = workspace
    const entries = await invoke('sprite_catalog', { path: requestedPath })
    if (workspace !== requestedPath) return
    spriteEntries = entries
    spriteEntriesLoaded = true
    spriteCatalogVersion += 1
    productionTextPartsCache.clear()
    selectedSpriteName = refreshedSelection(selectedSpriteName, spriteEntries.map((sprite) => sprite.name))
  }

  async function loadJsonFiles() {
    if (!workspace) return
    const requestedPath = workspace
    const files = await invoke('json_files', { path: requestedPath })
    if (workspace !== requestedPath) return
    jsonFiles = files
    jsonFilesLoaded = true
    if (!selectedJsonKey && jsonFiles.length) selectJsonFile(jsonFiles[0])
    else if (selectedJsonKey) selectJsonFileByKey(selectedJsonKey, selectedJsonPath)
  }

  async function ensureCompletionItems() {
    if (!workspace || completionItemsLoaded) return
    if (!completionItemsLoading) {
      completionItemsLoading = loadCompletionItems()
        .catch((error) => { log = String(error) })
        .finally(() => { completionItemsLoading = null })
    }
    await completionItemsLoading
  }

  function clampJsonCompletionIndex(length) {
    if (!length) {
      jsonCompletionIndex = 0
    } else if (jsonCompletionIndex >= length) {
      jsonCompletionIndex = length - 1
    } else if (jsonCompletionIndex < 0) {
      jsonCompletionIndex = 0
    }
  }

  function closeJsonCompletion() {
    jsonCompletion = null
    jsonCompletionIndex = 0
  }

  function jsonCompletionPosition(target) {
    const rect = target.getBoundingClientRect()
    const viewportPadding = 10
    const width = Math.min(Math.max(rect.width, 300), Math.max(300, window.innerWidth - viewportPadding * 2))
    const left = Math.min(
      Math.max(viewportPadding, rect.left),
      Math.max(viewportPadding, window.innerWidth - width - viewportPadding)
    )
    const menuHeight = 286
    const below = rect.bottom + 6
    const top = below + menuHeight <= window.innerHeight - viewportPadding
      ? below
      : Math.max(viewportPadding, rect.top - menuHeight - 6)
    return { left, top, width }
  }

  function syncJsonCompletion(target) {
    if (!target?.matches?.('[data-json-autocomplete]') || target.disabled || target.readOnly) {
      closeJsonCompletion()
      return
    }
    const context = findJsonCompletionContext(target.value, target.selectionStart)
    if (!context) {
      closeJsonCompletion()
      return
    }
    jsonCompletion = {
      target,
      context,
      position: jsonCompletionPosition(target),
      layer: target.closest?.('[data-input-layer]')?.dataset?.inputLayer || activeInputLayer
    }
    jsonCompletionIndex = 0
    if (!completionItemsLoaded) {
      void ensureCompletionItems().then(() => {
        if (jsonCompletion?.target === target) syncJsonCompletion(target)
      })
    }
  }

  function prepareJsonCompletion(event) {
    const target = event.currentTarget
    if (!target?.matches?.('[data-json-autocomplete]')) return
    void Promise.all([ensureCompletionItems(), ensureJsonFiles()]).then(() => {
      if (document.activeElement === target) syncJsonCompletion(target)
    })
  }

  function handleJsonCompletionInput(event) {
    syncJsonCompletion(event.currentTarget)
  }

  function handleJsonCompletionKeydown(event) {
    if (!jsonCompletion || event.target !== jsonCompletion.target) return false
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      event.stopPropagation()
      jsonCompletionIndex = Math.min(jsonCompletionIndex + 1, activeJsonCompletionOptions.length - 1)
      scrollActiveJsonCompletionIntoView()
      return true
    }
    if (event.key === 'ArrowUp') {
      event.preventDefault()
      event.stopPropagation()
      jsonCompletionIndex = Math.max(jsonCompletionIndex - 1, 0)
      scrollActiveJsonCompletionIntoView()
      return true
    }
    if ((event.key === 'Enter' || event.key === 'Tab') && activeJsonCompletionOptions[jsonCompletionIndex]) {
      event.preventDefault()
      event.stopPropagation()
      void chooseJsonCompletion(activeJsonCompletionOptions[jsonCompletionIndex])
      return true
    }
    if (event.key === 'Escape') {
      event.preventDefault()
      event.stopPropagation()
      closeJsonCompletion()
      return true
    }
    return false
  }

  function scrollActiveJsonCompletionIntoView() {
    void tick().then(() => {
      document
        .querySelector('.json-autocomplete-menu button[aria-selected="true"]')
        ?.scrollIntoView({ block: 'nearest' })
    })
  }

  async function chooseJsonCompletion(option) {
    const current = jsonCompletion
    if (!current?.target || !option) return
    const target = current.target
    const result = applyJsonCompletion(target.value, current.context, option)
    target.value = result.value
    target.dispatchEvent(new Event('input', { bubbles: true }))
    await tick()
    target.focus()
    target.setSelectionRange?.(result.cursor, result.cursor)
    if (result.complete) closeJsonCompletion()
    else syncJsonCompletion(target)
  }

  async function ensureSpriteCatalog() {
    if (!workspace || spriteEntriesLoaded) return
    if (!spriteEntriesLoading) {
      spriteEntriesLoading = loadSpriteCatalog()
        .catch((error) => { log = String(error) })
        .finally(() => { spriteEntriesLoading = null })
    }
    await spriteEntriesLoading
  }

  async function ensureJsonFiles() {
    if (!workspace || jsonFilesLoaded) return
    if (!jsonFilesLoading) {
      jsonFilesLoading = loadJsonFiles()
        .catch((error) => { log = String(error) })
        .finally(() => { jsonFilesLoading = null })
    }
    await jsonFilesLoading
  }

  function selectJsonFile(file, path = [], record = false) {
    if (!file) return
    selectedJsonKey = file.key
    jsonDraft = deepClone(file.value)
    jsonTextDraft = prettyJson(file.value)
    jsonParseResult = { ok: true, value: deepClone(file.value), error: '' }
    selectedJsonPath = path
    jsonEditorScrollTop = 0
    jsonEditorScrollLeft = 0
    jsonActiveLine = 1
    jsonSearchMatches = []
    jsonSearchMatchIndex = -1
    jsonNavigationHint = path.length ? `Opening ${path.join('.')}` : ''
    expandedJsonPaths = { '': true, ...expandedAncestors(path) }
    if (record) recordNavigationHistory({ tab: 'json', jsonKey: file.key, jsonPath: path.join('.') })
  }

  function selectJsonFileByKey(key, path = []) {
    const file = jsonFiles.find((item) => item.key === key)
    if (!file) {
      selectedJsonKey = key
      jsonTextDraft = ''
      jsonParseResult = { ok: true, value: null, error: '' }
      selectedJsonPath = path
      jsonSearch = key
      jsonPathSearch = path.join('.')
      return
    }
    selectJsonFile(file, path)
  }

  function selectSprite(name, record = false) {
    selectedSpriteName = name
    if (!spriteEntries.some((sprite) => sprite.name === name)) {
      spriteSearch = name
    }
    if (record) recordNavigationHistory({ tab: 'sprites', sprite: name })
  }

  function deepClone(value) {
    return value == null ? value : JSON.parse(JSON.stringify(value))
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

  async function refreshArgPreviews(names, values, table, language, path, open) {
    const token = ++argRenderToken
    if (!open || !names.length) {
      argRenderedValues = {}
      return
    }
    const fallback = {}
    for (const name of names) {
      fallback[name] = renderArgValue(values[name] || '')
    }
    if (!path || !table) {
      argRenderedValues = fallback
      return
    }
    const next = { ...fallback }
    await Promise.all(names.map(async (name) => {
      const value = values[name] || ''
      if (!value) {
        next[name] = ''
        return
      }
      try {
        const rendered = await invoke('resolve_preview', {
          path,
          table,
          language,
          value
        })
        next[name] = rendered || fallback[name] || value
      } catch (_error) {
        next[name] = fallback[name] || value
      }
    }))
    if (token === argRenderToken) argRenderedValues = next
  }

  async function refreshFormatGroupArgPreviews(groups, table, language, path, open) {
    const entries = (groups || []).flatMap((group) => (group.argNames || []).map((name) => ({
      key: `${group.id}:${name}`,
      value: group.argValues?.[name] || ''
    })))

    if (!open || !entries.length) {
      formatGroupArgPreviews = {}
      return
    }

    const resolvedEntries = await Promise.all(entries.map(async (entry) => {
      const fallback = renderArgValue(entry.value)
      if (!path || !table || !entry.value) {
        return [entry.key, { raw: entry.value, value: fallback }]
      }
      try {
        const rendered = await invoke('resolve_preview', {
          path,
          table,
          language,
          value: entry.value
        })
        return [entry.key, { raw: entry.value, value: rendered || fallback || entry.value }]
      } catch (_error) {
        return [entry.key, { raw: entry.value, value: fallback || entry.value }]
      }
    }))
    const currentValues = new Map(formatGroups.flatMap((group) => (group.argNames || []).map((name) => [
      `${group.id}:${name}`,
      group.argValues?.[name] || ''
    ])))
    const currentEntries = resolvedEntries.filter(([key, preview]) => currentValues.get(key) === preview.raw)
    if (currentEntries.length) {
      formatGroupArgPreviews = { ...formatGroupArgPreviews, ...Object.fromEntries(currentEntries) }
    }
  }

  function formatGroupArgPreview(previews, groupId, name, rawValue) {
    const preview = previews[`${groupId}:${name}`]
    const value = preview?.raw === (rawValue || '')
      ? preview.value
      : renderArgValue(rawValue || '')
    return { text: compactArgValue(value), value }
  }

  function argPreviewValue(name) {
    return argRenderedValues[name] || renderArgValue(newArgValues[name] || '')
  }

  async function createKey() {
    if (!workspaceMutationAvailable()) return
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
      const editLanguage = isFormatTable ? selectedLanguage : activeComposerRenderLanguage
      composerLanguageValues = { ...composerLanguageValues, [editLanguage]: value }
      draftValue = value
      closeComposer()
      await saveTranslation({ language: editLanguage, value })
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
      rememberReferenceCompletion(selectedTable, newKey, value)
      invalidateCompletionItems()
      creatingKey = false
      await loadRows()
      await chooseRow({ key: newKey })
      await refreshUndoState()
      log = `Created ${newKey}. Backup: ${backup}`
    })
  }

  async function deleteSelectedRow() {
    if (!workspaceMutationAvailable()) return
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
      forgetReferenceCompletion(selectedTable, rowKey)
      invalidateCompletionItems()
      selectedRow = null
      draftKey = ''
      draftId = ''
      draftValue = ''
      preview = null
      rowRefs = null
      await loadRows()
      await refreshUndoState()
      log = `Deleted ${rowKey}. Backup: ${backup}`
    })
  }

  function closeComposer() {
    closeJsonCompletion()
    if (composerMode === 'arg' && composerParent) {
      restoreComposer(composerParent)
      composerParent = null
      return
    }
    creatingKey = false
    composerMode = 'create'
    composerArg = ''
    composerParent = null
    composerLanguageValues = {}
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
      argValues: { ...newArgValues },
      argRenderedValues: { ...argRenderedValues },
      formatGroups: formatGroups.map((group) => ({
        ...group,
        argNames: [...group.argNames],
        argValues: { ...group.argValues }
      })),
      activeFormatGroupId,
      manualOverride: useManualOverride,
      previewLanguage: activeComposerRenderLanguage,
      languageValues: { ...composerLanguageValues }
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
    argRenderedValues = snapshot.argRenderedValues || {}
    formatGroups = snapshot.formatGroups || []
    activeFormatGroupId = snapshot.activeFormatGroupId ?? formatGroups[0]?.id ?? null
    useManualOverride = snapshot.manualOverride
    composerRenderLanguage = snapshot.previewLanguage || activeRenderLanguage
    composerLanguageValues = snapshot.languageValues || {}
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
    const cacheKey = `${activeTable?.style || ''}\u0001${styleVersion}\u0001${spriteCatalogVersion}\u0001${value || ''}`
    const cached = productionTextPartsCache.get(cacheKey)
    if (cached) return cached
    const parts = []
    const stack = []
    const pattern = /<(\/)?(stype|style|color|b|i|size|sprite)([^>]*)>/g
    let last = 0
    for (const match of (value || '').matchAll(pattern)) {
      if (match.index > last) {
        parts.push({ kind: 'text', text: value.slice(last, match.index), classes: activeClasses(stack), style: activeStyle(stack) })
      }
      if (match[2] === 'sprite' && !match[1]) {
        const name = spriteNameFromAttrs(match[3] || '')
        parts.push({
          kind: 'sprite',
          name,
          sprite: spriteCatalog[name],
          text: '',
          classes: activeClasses(stack),
          style: `${activeStyle(stack)}; ${spriteStyle(spriteCatalog[name])}`.trim()
        })
      } else if (match[1]) {
        stack.pop()
      } else {
        stack.push(styleToken(match[2], styleValueFromAttrs(match[3] || '')))
      }
      last = match.index + match[0].length
    }
    if (last < (value || '').length) {
      parts.push({ kind: 'text', text: value.slice(last), classes: activeClasses(stack), style: activeStyle(stack) })
    }
    const result = parts.length ? parts : [{ kind: 'text', text: '-', classes: '', style: '' }]
    productionTextPartsCache.set(cacheKey, result)
    if (productionTextPartsCache.size > productionTextPartsCacheLimit) {
      productionTextPartsCache.delete(productionTextPartsCache.keys().next().value)
    }
    return result
  }

  function styleValueFromAttrs(attrs) {
    const text = attrs.trim()
    return text.match(/^[.=](.+)$/)?.[1]?.trim() || ''
  }

  function spriteNameFromAttrs(attrs) {
    return attrs.match(/\bname\s*=\s*"([^"]+)"/)?.[1]
      || attrs.match(/\bname\s*=\s*'([^']+)'/)?.[1]
      || attrs.match(/\bname\s*=\s*([^\s>]+)/)?.[1]?.replace(/\/$/, '')
      || ''
  }

  function fileSystemPathForAssetUrl(path = '') {
    return workspacePathWithoutCanonicalPrefix(path)
  }

  function assetFilePath(rootPath, imagePath) {
    const root = fileSystemPathForAssetUrl(rootPath).replace(/[\\/]+$/, '')
    const image = fileSystemPathForAssetUrl(imagePath)
    if (/^[a-z]:[\\/]/i.test(image) || image.startsWith('\\\\') || image.startsWith('/')) return image
    const separator = root.includes('\\') ? '\\' : '/'
    return `${root}${separator}${image.replace(/^[\\/]+/, '').replace(/[\\/]+/g, separator)}`
  }

  function buildSpriteCatalog(entries, path) {
    const catalog = {}
    for (const entry of entries || []) {
      const filePath = assetFilePath(path, entry.image_path)
      let url = filePath
      try {
        url = convertFileSrc(filePath)
      } catch (_error) {
        url = filePath
      }
      catalog[entry.name] = { ...entry, url }
    }
    return catalog
  }

  function spriteStyle(sprite) {
    if (!sprite) return ''
    const target = 20
    const scale = target / Math.max(sprite.width || target, sprite.height || target)
    const y = Math.max(0, (sprite.sheet_height || sprite.height || 0) - (sprite.y || 0) - (sprite.height || 0))
    return [
      `width: ${Math.max(1, Math.round((sprite.width || target) * scale))}px`,
      `height: ${Math.max(1, Math.round((sprite.height || target) * scale))}px`,
      `background-image: url("${sprite.url}")`,
      `background-size: ${Math.round((sprite.sheet_width || sprite.width) * scale)}px ${Math.round((sprite.sheet_height || sprite.height) * scale)}px`,
      `background-position: -${Math.round((sprite.x || 0) * scale)}px -${Math.round(y * scale)}px`
    ].join('; ')
  }

  function spritePreviewStyle(sprite, target = 96) {
    if (!sprite) return ''
    const scale = target / Math.max(sprite.width || target, sprite.height || target)
    const y = Math.max(0, (sprite.sheet_height || sprite.height || 0) - (sprite.y || 0) - (sprite.height || 0))
    return [
      `width: ${Math.max(1, Math.round((sprite.width || target) * scale))}px`,
      `height: ${Math.max(1, Math.round((sprite.height || target) * scale))}px`,
      `background-image: url("${sprite.url}")`,
      `background-size: ${Math.round((sprite.sheet_width || sprite.width) * scale)}px ${Math.round((sprite.sheet_height || sprite.height) * scale)}px`,
      `background-position: -${Math.round((sprite.x || 0) * scale)}px -${Math.round(y * scale)}px`
    ].join('; ')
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
    const config = styleConfig(value || activeTable?.style || '')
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

  function styleConfig(name) {
    return state?.styles?.[name] || null
  }

  function flattenStyles(styles) {
    return Object.entries(styles || {}).map(([name, config]) => ({
      name,
      config,
      css: styleEntryCss(config),
      text: `${name} sample`
    }))
  }

  function filterStyles(styles, search) {
    const query = normalizeSearchText(search)
    if (!query) return styles
    return styles.filter((item) => normalizeSearchText(`${item.name} ${styleConfigText(item.config)}`).includes(query))
  }

  function selectStyle(name, record = true) {
    if (!name || !state?.styles?.[name]) return
    selectedStyleName = name
    if (record) recordNavigationHistory({ tab: 'styles', style: name })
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
      const config = tag === 'style' || tag === 'stype' ? styleConfig(name) : null
      usages.push({
        tag,
        name,
        config,
        css: config ? styleEntryCss(config) : tag === 'color' ? colorStyle(name) : '',
        sample: tag === 'color' ? 'Color sample' : `${name} sample`
      })
    }
    if (activeTable?.style && !seen.has(`table:${activeTable.style}`)) {
      const config = styleConfig(activeTable.style)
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

  function normalizedStyleEntry(config = {}) {
    return {
      color: config.color || '',
      style: config.style || '',
      size: config.size || '',
      start: config.start || '',
      end: config.end || ''
    }
  }

  function updateStyleEntry(name, patch) {
    const nextStyles = deepClone(state?.styles || {})
    nextStyles[name] = normalizedStyleEntry({ ...nextStyles[name], ...patch })
    state = { ...state, styles: nextStyles }
    selectedStyleName = name
    styleDirty = true
    styleVersion += 1
    productionTextPartsCache.clear()
  }

  function toggleStyleFlag(name, flag) {
    const entry = normalizedStyleEntry(state?.styles?.[name])
    const parts = new Set(entry.style.split(',').map((item) => item.trim()).filter(Boolean))
    if (parts.has(flag)) parts.delete(flag)
    else parts.add(flag)
    updateStyleEntry(name, { style: [...parts].join(',') })
  }

  function styleHasFlag(config, flag) {
    return (config?.style || '').split(',').map((item) => item.trim()).includes(flag)
  }

  function colorInputValue(value) {
    return /^#[0-9a-f]{6}$/i.test(value || '') ? value : '#ffffff'
  }

  async function startCreatingStyle() {
    if (!workspace || workspaceWritesLocked) return
    creatingStyle = true
    newStyleName = ''
    await tick()
    newStyleNameInput?.focus()
  }

  function cancelCreatingStyle() {
    creatingStyle = false
    newStyleName = ''
  }

  function createStyle(event) {
    event?.preventDefault()
    const name = newStyleName.trim()
    if (!name) return
    if (state?.styles?.[name]) {
      log = `Style "${name}" already exists.`
      newStyleNameInput?.focus()
      newStyleNameInput?.select()
      return
    }
    updateStyleEntry(name, { color: '#9ce357' })
    styleSearch = ''
    creatingStyle = false
    newStyleName = ''
  }

  function deleteStyle(name) {
    if (!window.confirm(`Delete style ${name}?`)) return
    const currentIndex = allStyles.findIndex((item) => item.name === name)
    const nextStyles = deepClone(state?.styles || {})
    delete nextStyles[name]
    state = { ...state, styles: nextStyles }
    if (selectedStyleName === name) {
      const remainingNames = Object.keys(nextStyles)
      selectedStyleName = remainingNames[Math.min(Math.max(currentIndex, 0), remainingNames.length - 1)] || ''
    }
    styleDirty = true
    styleVersion += 1
    productionTextPartsCache.clear()
  }

  function discardStyleChanges() {
    state = { ...state, styles: deepClone(savedStyles) }
    styleDirty = false
    styleVersion += 1
    productionTextPartsCache.clear()
    if (!state?.styles?.[selectedStyleName]) selectedStyleName = Object.keys(state?.styles || {})[0] || ''
    log = 'Discarded unsaved style changes.'
  }

  async function saveStyles() {
    if (!workspaceMutationAvailable()) return
    if (!workspace || !styleDirty) return
    await run(async () => {
      const backup = await invoke('save_styles', { path: workspace, styles: state?.styles || {} })
      const refreshed = await invoke('open_workspace', { path: workspace })
      state = { ...state, styles: refreshed.styles, validation: refreshed.validation }
      savedStyles = deepClone(refreshed.styles || {})
      styleDirty = false
      styleVersion += 1
      productionTextPartsCache.clear()
      await refreshUndoState()
      void refreshValidationBadge()
      log = `Saved styles. Backup: ${backup}`
    })
  }

  function syncNewArgValues(names) {
    const next = { ...newArgValues }
    const nextRendered = { ...argRenderedValues }
    let changed = false
    let renderedChanged = false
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
    for (const key of Object.keys(nextRendered)) {
      if (!names.includes(key)) {
        delete nextRendered[key]
        renderedChanged = true
      }
    }
    if (changed) newArgValues = next
    if (renderedChanged) argRenderedValues = nextRendered
  }

  function updateNewArg(name, value) {
    newArgValues = { ...newArgValues, [name]: value }
    argRenderedValues = { ...argRenderedValues, [name]: '' }
  }

  function closeFloatingPanels() {
    createTablePickerOpen = false
    sourceRefOpen = false
    referenceKeyOpen = false
    tableBrowserOpen = false
    editorContextOpen = false
    closeAliasExpandPicker()
    for (const details of document.querySelectorAll('details[data-dropdown][open]')) {
      details.removeAttribute('open')
    }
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

  function clampReferenceKeyIndex(length) {
    if (!length) {
      referenceKeyIndex = 0
    } else if (referenceKeyIndex >= length) {
      referenceKeyIndex = length - 1
    } else if (referenceKeyIndex < 0) {
      referenceKeyIndex = 0
    }
  }

  function chooseReferenceKeyOption(option) {
    if (!option) return
    const ref = parseSourceRef(option.label || option.value)
    if (ref.table && ref.key) loadReferenceDetails(ref)
  }

  function handleReferenceKeyKeydown(event) {
    if (!referenceKeyOpen && ['ArrowDown', 'ArrowUp'].includes(event.key)) {
      referenceKeyOpen = true
    }
    if (!referenceKeyOpen && event.key !== 'Enter') return
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      referenceKeyIndex = Math.min(referenceKeyIndex + 1, referenceKeyOptions.length - 1)
      keepActiveOptionVisible(event.currentTarget, referenceKeyIndex)
    } else if (event.key === 'ArrowUp') {
      event.preventDefault()
      referenceKeyIndex = Math.max(referenceKeyIndex - 1, 0)
      keepActiveOptionVisible(event.currentTarget, referenceKeyIndex)
    } else if (event.key === 'Enter') {
      event.preventDefault()
      if (referenceKeyOpen && referenceKeyOptions[referenceKeyIndex]) chooseReferenceKeyOption(referenceKeyOptions[referenceKeyIndex])
      else loadReferenceDetails(parseSourceRef(referenceKeyInput))
    } else if (event.key === 'Escape') {
      event.preventDefault()
      referenceKeyOpen = false
    }
  }

  async function chooseSourceOption(option) {
    if (formatGroups.length && !useManualOverride && activeFormatGroupId) {
      await chooseFormatGroupSource(option)
      return
    }
    if (option?.kind === 'source-string') {
      updateSourceRef('')
      useManualOverride = true
      sourceRefOpen = false
      return
    }
    if (option?.kind === 'json') {
      updateSourceRef('')
      newValue = option.value
      useManualOverride = true
      sourceRefOpen = false
      return
    }
    if (option?.kind === 'alias') {
      const ref = parseSingleCsvReference(option.value)
      if (ref) {
        useManualOverride = false
        await updateSourceRef(`${ref.table}#${ref.key}`)
      } else {
        await updateSourceRef('')
        newValue = option.value
        useManualOverride = true
      }
      sourceRefOpen = false
      return
    }
    chooseSourceRef(option)
  }

  function setTextMode(enabled) {
    useManualOverride = enabled
    if (enabled) sourceRefOpen = false
    if (!enabled && !formatGroups.length) addFormatGroup()
  }

  function handleSourceRefKeydown(event) {
    if (useManualOverride) return
    if (!sourceRefOpen && ['ArrowDown', 'ArrowUp'].includes(event.key)) {
      sourceRefOpen = true
    }
    if (!sourceRefOpen) return
    if (event.key === 'ArrowDown') {
      event.preventDefault()
      sourceRefIndex = Math.min(sourceRefIndex + 1, sourceRefOptions.length - 1)
      keepActiveOptionVisible(event.currentTarget, sourceRefIndex)
    } else if (event.key === 'ArrowUp') {
      event.preventDefault()
      sourceRefIndex = Math.max(sourceRefIndex - 1, 0)
      keepActiveOptionVisible(event.currentTarget, sourceRefIndex)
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
      sourceCompletionSearchItems,
      normalizeSourceRef(queryText),
      120
    )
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
    if (item.kind === 'json') {
      await updateSourceRef('')
      newValue = item.value
      useManualOverride = true
      sourceRefOpen = false
      return
    }
    useManualOverride = false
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

  function parseFormatGroups(value) {
    const text = (value || '').trim()
    if (!text) return []
    const groups = []
    let index = 0
    while (index < text.length) {
      while (index < text.length && /\s/.test(text[index])) index += 1
      if (index >= text.length) break
      if (!text.startsWith('[:', index)) return []
      const end = findTopLevelFormatEnd(text, index)
      if (end < 0) return []
      const parsed = parseFormatCall(text.slice(index, end + 2))
      if (!parsed) return []
      groups.push(parsed)
      index = end + 2
    }
    return groups
  }

  function findTopLevelFormatEnd(value, start) {
    let depth = 0
    for (let index = start; index < value.length - 1; index += 1) {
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

  function createFormatGroup(parsed = null) {
    const args = parsed?.args || []
    return {
      id: nextFormatGroupId++,
      sourceRef: parsed ? `${parsed.table}#${parsed.key}` : '',
      sourceValue: '',
      argNames: args.map((_, index) => String(index)),
      argValues: Object.fromEntries(args.map((arg, index) => [String(index), arg]))
    }
  }

  function addFormatGroup() {
    const group = createFormatGroup()
    formatGroups = [...formatGroups, group]
    activeFormatGroupId = group.id
    sourceRefOpen = false
  }

  function removeFormatGroup(id) {
    formatGroups = formatGroups.filter((group) => group.id !== id)
    if (activeFormatGroupId === id) {
      activeFormatGroupId = formatGroups[0]?.id ?? null
      sourceRefOpen = false
    }
  }

  async function updateFormatGroupSource(id, value) {
    formatGroups = formatGroups.map((group) => group.id === id
      ? { ...group, sourceRef: value, sourceValue: '' }
      : group)
    await hydrateFormatGroupSource(id)
  }

  async function hydrateFormatGroupSource(id) {
    const group = formatGroups.find((item) => item.id === id)
    const source = parseSourceRef(group?.sourceRef)
    if (!group || !source.table || !source.key) {
      updateFormatGroupDetails(id, '')
      return
    }
    let sourceValue = ''
    try {
      const row = await invoke('get_row', {
        path: workspace,
        table: source.table,
        key: source.key
      })
      sourceValue = rowValueForRender(row)
    } catch (_error) {
      const completion = completionItemLookup.get(`reference:${source.table}#${source.key}`)
      sourceValue = completion?.preview || completion?.value || ''
    }
    const current = formatGroups.find((item) => item.id === id)
    if (current?.sourceRef === group.sourceRef) updateFormatGroupDetails(id, sourceValue)
  }

  function updateFormatGroupDetails(id, sourceValue) {
    formatGroups = formatGroups.map((group) => {
      if (group.id !== id) return group
      if (!sourceValue) return { ...group, sourceValue: '' }
      const argNames = formatArgumentNames(sourceValue)
      const previousValues = Object.values(group.argValues)
      const argValues = {}
      argNames.forEach((name, index) => {
        argValues[name] = group.argValues[name] ?? previousValues[index] ?? defaultSampleValue(name)
      })
      return { ...group, sourceValue, argNames, argValues }
    })
  }

  function updateFormatGroupArg(id, name, value) {
    formatGroups = formatGroups.map((group) => group.id === id
      ? { ...group, argValues: { ...group.argValues, [name]: value } }
      : group)
  }

  async function chooseFormatGroupSource(option) {
    const id = activeFormatGroupId
    if (!id || !option) return
    if (option.kind === 'alias') {
      const ref = parseSingleCsvReference(option.value)
      if (ref) await updateFormatGroupSource(id, `${ref.table}#${ref.key}`)
    } else {
      await updateFormatGroupSource(id, option.label || normalizeSourceRef(option.value))
    }
    sourceRefOpen = false
  }

  function formatGroupValue(group) {
    const source = parseSourceRef(group.sourceRef)
    if (!source.table || !source.key) return ''
    const args = group.argNames.map((name) => group.argValues[name] || '')
    return `[:[${source.table}#${source.key}]${args.length ? `::${args.join('::')}` : ''}:]`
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
    if (source.table && source.key && selectedSourceValue && !useManualOverride) {
      return applyFormatSamples(newArgTemplate, mapRenderedArgs(newArgNames, newArgValues))
    }
    if (source.table && source.key && !useManualOverride) {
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
    if (!useManualOverride && formatGroups.length) {
      return formatGroups.map(formatGroupValue).filter(Boolean).join('\n')
    }
    const source = parseSourceRef(newSourceRef)
    if (source.table && source.key && !useManualOverride) {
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

  function renderedBoxStyle(value) {
    const lineCount = Math.max(1, String(value || '').split(/\r\n|\r|\n/).length)
    return `--render-line-count: ${lineCount}`
  }

  function comboPreviewValue(item) {
    if (!item) return ''
    if (item.kind === 'source-string') return item.value
    const rendered = item.preview || renderArgValue(item.value) || item.value
    return compactArgValue(rendered)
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
      if (!ref.table || !ref.key) continue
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
      } else if (completionItemsLoaded && !completionItemLookup.has(`reference:${ref.table}#${ref.key}`)) {
        issues.push({ level: 'error', text: `Reference "${ref.table}#${ref.key}" does not exist.` })
      }
    }
    for (const ref of jsonReferenceTokens(value)) {
      if (!ref.path) continue
      const key = `json:${ref.path}`
      if (seen.has(key)) continue
      seen.add(key)
      if (completionItemsLoaded && !completionItemLookup.has(`json:${ref.path}`)) {
        issues.push({ level: 'error', text: `JSON reference "${ref.path}" does not exist.` })
      }
    }
    for (const name of spriteReferenceNames(value)) {
      const key = `sprite:${name}`
      if (seen.has(key)) continue
      seen.add(key)
      if (!spriteCatalog[name]) {
        const suggestion = closestString(name, Object.keys(spriteCatalog))
        issues.push({
          level: 'error',
          text: suggestion
            ? `Sprite "${name}" does not exist. Did you mean "${suggestion}"?`
            : `Sprite "${name}" does not exist.`
        })
      }
    }
  }

  function csvReferenceTokens(value) {
    const refs = []
    const pattern = /\[([A-Za-z0-9_.-]+)#([^\]\s]+)\]/g
    for (const match of (value || '').matchAll(pattern)) {
      const table = (match[1] || '').trim()
      const key = cleanReferenceKey(match[2])
      if (table && key) refs.push({ table, key })
    }
    return refs
  }

  function jsonReferenceTokens(value) {
    const refs = []
    const pattern = /\[(?:json|j)\.([^\]\s]+)\]/g
    for (const match of (value || '').matchAll(pattern)) {
      refs.push({ raw: match[1], path: normalizeJsonReferencePath(match[1]) })
    }
    return refs
  }

  function normalizeJsonReferencePath(value) {
    const parts = (value || '').trim().split('.').filter(Boolean)
    if (parts.length < 2) return ''
    const last = parts[parts.length - 1]
    const formatIndex = last.lastIndexOf(':')
    if (formatIndex > 0 && formatIndex < last.length - 1) {
      parts[parts.length - 1] = last.slice(0, formatIndex)
    }
    return parts.join('.')
  }

  function spriteReferenceNames(value) {
    const names = []
    const pattern = /<sprite\b[^>]*\bname\s*=\s*(?:"([^"]+)"|'([^']+)'|([^\s>]+))[^>]*>/g
    for (const match of (value || '').matchAll(pattern)) {
      const name = (match[1] || match[2] || match[3] || '').replace(/\/$/, '')
      if (name) names.push(name)
    }
    return names
  }

  function closestString(value, options) {
    let best = null
    for (const option of options || []) {
      const score = levenshtein(value.toLowerCase(), option.toLowerCase())
      if (score <= 3 && (!best || score < best.score)) best = { value: option, score }
    }
    return best?.value || ''
  }

  function levenshtein(a, b) {
    const costs = Array.from({ length: b.length + 1 }, (_, index) => index)
    for (let i = 0; i < a.length; i += 1) {
      let last = i
      costs[0] = i + 1
      for (let j = 0; j < b.length; j += 1) {
        const old = costs[j + 1]
        costs[j + 1] = a[i] === b[j] ? last : 1 + Math.min(last, costs[j], costs[j + 1])
        last = old
      }
    }
    return costs[b.length]
  }

  function languageShortName(language) {
    const matches = [...(language || '').matchAll(/\(([^()]+)\)/g)]
    return (matches.at(-1)?.[1] || language || '').trim()
  }

  function pathKey(path) {
    return (path || []).join('.')
  }

  function pathStringToArray(value) {
    return (value || '').split('.').filter(Boolean)
  }

  function scheduleJsonValidation() {
    if (jsonValidationTimer) clearTimeout(jsonValidationTimer)
    jsonValidationTimer = setTimeout(() => {
      jsonParseResult = parseJsonText(jsonTextDraft)
      jsonValidationTimer = null
    }, 120)
  }

  function updateJsonSearchMatches(focusFirst = false) {
    jsonSearchMatches = findJsonSearchMatches(jsonTextDraft, jsonPathSearch)
    if (!jsonSearchMatches.length) {
      jsonSearchMatchIndex = -1
      return
    }
    jsonSearchMatchIndex = Math.min(Math.max(jsonSearchMatchIndex, 0), jsonSearchMatches.length - 1)
    if (focusFirst) {
      jsonSearchMatchIndex = 0
      revealJsonOffset(jsonSearchMatches[0].offset, jsonSearchMatches[0].length, { focusEditor: false })
    }
  }

  function scheduleJsonSearchRefresh() {
    if (!jsonPathSearch.trim()) return
    if (jsonSearchTimer) clearTimeout(jsonSearchTimer)
    jsonSearchTimer = setTimeout(() => {
      updateJsonSearchMatches(false)
      jsonSearchTimer = null
    }, 100)
  }

  function handleJsonSearchInput(event) {
    jsonPathSearch = event.currentTarget.value
    jsonNavigationHint = ''
    updateJsonSearchMatches(true)
  }

  function goJsonSearch(direction) {
    if (!jsonSearchMatches.length) updateJsonSearchMatches(false)
    if (!jsonSearchMatches.length) return
    jsonSearchMatchIndex = (jsonSearchMatchIndex + direction + jsonSearchMatches.length) % jsonSearchMatches.length
    const match = jsonSearchMatches[jsonSearchMatchIndex]
    revealJsonOffset(match.offset, match.length, { focusEditor: false })
  }

  async function revealJsonOffset(offset, length = 0, options = {}) {
    await tick()
    if (!jsonEditorTextarea) return
    const focusEditor = options.focusEditor !== false
    const line = lineAtOffset(jsonTextDraft, offset)
    jsonActiveLine = line
    const nextScrollTop = Math.max(0, (line - 1) * JSON_EDITOR_LINE_HEIGHT - (jsonEditorHeight || 520) * 0.35)
    jsonEditorTextarea.scrollTop = nextScrollTop
    jsonEditorTextarea.scrollLeft = 0
    jsonEditorScrollTop = nextScrollTop
    jsonEditorScrollLeft = 0
    if (focusEditor) {
      jsonEditorTextarea.focus()
      jsonEditorTextarea.setSelectionRange(offset, offset + length)
    }
  }

  async function revealJsonPath(path) {
    if (!path?.length) {
      await revealJsonOffset(0, 0)
      return
    }
    await tick()
    const position = findJsonPathPosition(jsonTextDraft, path, selectedJsonFile?.paths || [])
    if (!position) {
      jsonPathSearch = path[path.length - 1] || path.join('.')
      updateJsonSearchMatches(true)
      jsonNavigationHint = `JSON path not found: ${path.join('.')}`
      return
    }
    selectedJsonPath = path
    jsonNavigationHint = `Selected ${path.join('.')} at line ${position.line}`
    await revealJsonOffset(position.offset, String(path[path.length - 1] || '').length + 2)
  }

  function insertJsonTab(event) {
    if (event.key !== 'Tab') return
    event.preventDefault()
    const input = event.currentTarget
    const start = input.selectionStart ?? 0
    const end = input.selectionEnd ?? start
    jsonTextDraft = `${jsonTextDraft.slice(0, start)}  ${jsonTextDraft.slice(end)}`
    scheduleJsonValidation()
    requestAnimationFrame(() => {
      input.selectionStart = start + 2
      input.selectionEnd = start + 2
      updateJsonActiveLine({ currentTarget: input })
    })
  }

  function syncJsonEditorScroll(event) {
    jsonEditorScrollTop = event.currentTarget.scrollTop
    jsonEditorScrollLeft = event.currentTarget.scrollLeft
    jsonEditorHeight = event.currentTarget.clientHeight || jsonEditorHeight
  }

  function updateJsonActiveLine(event) {
    const input = event.currentTarget
    const position = input.selectionStart ?? 0
    jsonActiveLine = (input.value.slice(0, position).match(/\n/g)?.length || 0) + 1
  }

  function handleJsonTextInput(event) {
    jsonTextDraft = event.currentTarget.value
    updateJsonActiveLine(event)
    scheduleJsonValidation()
    scheduleJsonSearchRefresh()
  }

  function expandedAncestors(path) {
    const expanded = {}
    for (let index = 0; index <= path.length; index += 1) {
      expanded[pathKey(path.slice(0, index))] = true
    }
    return expanded
  }

  function jsonType(value) {
    if (Array.isArray(value)) return 'array'
    if (value === null) return 'null'
    return typeof value === 'object' ? 'object' : typeof value
  }

  function flattenJsonTree(value, search, expanded) {
    const rows = []
    const queryText = (search || '').trim().toLowerCase()
    function visit(current, path, key) {
      const type = jsonType(current)
      const keyText = key || (path.length ? path[path.length - 1] : selectedJsonKey || 'root')
      const pathText = pathKey(path)
      const valueText = scalarText(current)
      const haystack = `${pathText} ${keyText} ${type} ${valueText}`.toLowerCase()
      const matches = !queryText || haystack.includes(queryText)
      const expandable = type === 'object' || type === 'array'
      if (matches || !queryText) rows.push({ path, key: keyText, value: current, type, depth: path.length, expandable })
      if (!expandable) return
      const isOpen = queryText || expanded[pathText]
      if (!isOpen) return
      if (Array.isArray(current)) {
        current.forEach((item, index) => visit(item, [...path, String(index)], String(index)))
      } else {
        Object.entries(current || {}).forEach(([childKey, item]) => visit(item, [...path, childKey], childKey))
      }
    }
    visit(value, [], selectedJsonKey || 'root')
    return rows
  }

  function scalarText(value) {
    const type = jsonType(value)
    if (type === 'string') return value
    if (type === 'number' || type === 'boolean') return String(value)
    if (type === 'null') return 'null'
    if (type === 'array') return `${value.length} item${value.length === 1 ? '' : 's'}`
    return `${Object.keys(value || {}).length} key${Object.keys(value || {}).length === 1 ? '' : 's'}`
  }

  function getJsonAtPath(path) {
    let current = jsonDraft
    for (const part of path || []) {
      if (current == null) return undefined
      current = current[Array.isArray(current) ? Number(part) : part]
    }
    return current
  }

  function setJsonAtPath(path, nextValue) {
    if (!path.length) {
      jsonDraft = nextValue
      return
    }
    const next = deepClone(jsonDraft)
    let parent = next
    for (const part of path.slice(0, -1)) {
      parent = parent[Array.isArray(parent) ? Number(part) : part]
    }
    const last = path[path.length - 1]
    parent[Array.isArray(parent) ? Number(last) : last] = nextValue
    jsonDraft = next
  }

  function deleteJsonAtPath(path) {
    if (!path.length) return
    const next = deepClone(jsonDraft)
    let parent = next
    for (const part of path.slice(0, -1)) {
      parent = parent[Array.isArray(parent) ? Number(part) : part]
    }
    const last = path[path.length - 1]
    if (Array.isArray(parent)) parent.splice(Number(last), 1)
    else delete parent[last]
    jsonDraft = next
  }

  function parseJsonScalarInput(type, value) {
    if (type === 'string') return value
    if (type === 'number') return Number(value)
    if (type === 'boolean') return value === 'true'
    if (type === 'null') return null
    try {
      return JSON.parse(value)
    } catch (_error) {
      return value
    }
  }

  function changeJsonScalar(path, value) {
    const current = getJsonAtPath(path)
    const type = jsonType(current)
    const next = parseJsonScalarInput(type, value)
    if (type === 'number' && Number.isNaN(next)) return
    setJsonAtPath(path, next)
  }

  function changeJsonType(path, type) {
    const current = getJsonAtPath(path)
    if (jsonType(current) === type) return
    const defaults = { object: {}, array: [], string: '', number: 0, boolean: false, null: null }
    setJsonAtPath(path, deepClone(defaults[type]))
  }

  function addJsonChild(path) {
    const current = getJsonAtPath(path)
    if (Array.isArray(current)) {
      setJsonAtPath(path, [...current, ''])
      expandedJsonPaths = { ...expandedJsonPaths, [pathKey(path)]: true }
      return
    }
    if (!current || typeof current !== 'object') return
    const key = window.prompt('New key')
    if (!key?.trim()) return
    if (Object.prototype.hasOwnProperty.call(current, key.trim())) {
      window.alert(`Key "${key.trim()}" already exists.`)
      return
    }
    setJsonAtPath(path, { ...current, [key.trim()]: '' })
    expandedJsonPaths = { ...expandedJsonPaths, [pathKey(path)]: true }
  }

  function renameJsonKey(path) {
    if (!path.length) return
    const parentPath = path.slice(0, -1)
    const currentKey = path[path.length - 1]
    const parent = getJsonAtPath(parentPath)
    if (Array.isArray(parent) || !parent || typeof parent !== 'object') return
    const nextKey = window.prompt('Rename key', currentKey)
    if (!nextKey?.trim() || nextKey.trim() === currentKey) return
    if (Object.prototype.hasOwnProperty.call(parent, nextKey.trim())) {
      window.alert(`Key "${nextKey.trim()}" already exists.`)
      return
    }
    const nextParent = {}
    for (const [key, value] of Object.entries(parent)) {
      nextParent[key === currentKey ? nextKey.trim() : key] = value
    }
    setJsonAtPath(parentPath, nextParent)
    selectedJsonPath = [...parentPath, nextKey.trim()]
  }

  function moveJsonArrayItem(path, direction) {
    if (!path.length) return
    const parentPath = path.slice(0, -1)
    const index = Number(path[path.length - 1])
    const parent = getJsonAtPath(parentPath)
    if (!Array.isArray(parent)) return
    const nextIndex = index + direction
    if (nextIndex < 0 || nextIndex >= parent.length) return
    const next = [...parent]
    const [item] = next.splice(index, 1)
    next.splice(nextIndex, 0, item)
    setJsonAtPath(parentPath, next)
    selectedJsonPath = [...parentPath, String(nextIndex)]
  }

  async function saveJsonDraft() {
    if (!workspaceMutationAvailable()) return
    if (!selectedJsonKey || !jsonDirty) return
    const parsed = parseJsonText(jsonTextDraft)
    if (!parsed.ok) {
      log = `JSON is invalid: ${parsed.error}`
      return
    }
    await run(async () => {
      const backup = await invoke('save_json_file', { path: workspace, key: selectedJsonKey, value: parsed.value })
      await loadJsonFiles()
      invalidateCompletionItems()
      await refreshUndoState()
      log = `Saved ${selectedJsonKey}. Backup: ${backup}`
    })
  }

  function revertJsonDraft() {
    if (selectedJsonFile) selectJsonFile(selectedJsonFile, selectedJsonPath)
  }

  function edgeLabel(edge) {
    if (!edge) return ''
    if (edge.to?.type === 'csv') return `${edge.to.table}#${edge.to.key}`
    if (edge.to?.type === 'json') return `${edge.to.file}.${edge.to.path?.join('.')}`
    if (edge.to?.type === 'style') return edge.to.style
    if (edge.to?.type === 'format') return edge.to.format
    if (edge.to?.type === 'placeholder') return edge.to.name
    return edge.raw_text
  }

  function edgeFromLabel(edge) {
    if (!edge?.from) return 'workspace'
    return `${edge.from.table}#${edge.from.key}${edge.from.language ? ` · ${edge.from.language}` : ''}`
  }

  function edgeTargetRef(edge) {
    if (edge?.to?.type !== 'csv') return null
    return { table: edge.to.table, key: edge.to.key }
  }

  function edgeSourceRef(edge) {
    if (!edge?.from?.table || !edge?.from?.key) return null
    return { table: edge.from.table, key: edge.from.key }
  }

  async function inspectReferenceEdge(edge, direction) {
    const ref = direction === 'incoming' ? edgeSourceRef(edge) : edgeTargetRef(edge)
    if (ref) await loadReferenceDetails(ref)
  }

  async function navigateToIssue(issue) {
    if (!issue?.table || !issue?.key) return
    await openNavigationLocation({
      table: issue.table,
      key: issue.key,
      language: issue.language || issue.languages?.[0] || selectedLanguage
    }, true)
  }

  function issueQuickFix(issue) {
    if (issue?.code !== 'missing_sprite' || !issue.table || !issue.key) return null
    const match = (issue.message || '').match(/Sprite "([^"]+)" does not exist\. Did you mean "([^"]+)"/)
    if (!match) return null
    const from = match[1]
    const to = match[2]
    const type = from.toLowerCase() === to.toLowerCase() ? 'case_sensitive' : 'typo'
    return { kind: 'replace_sprite', type, from, to }
  }

  async function previewIssueQuickFixSelection(issues = selectedQuickFixableIssues) {
    const sourceIssues = issues.flatMap((issue) => issue.issues || [issue])
    const fixes = sourceIssues
      .map((issue) => ({ issue, fix: issueQuickFix(issue) }))
      .filter((item) => item.fix)
    if (!fixes.length) return
    const changes = await previewIssueQuickFixes(fixes)
    if (!changes.length) {
      log = 'No quick-fix changes to apply.'
      return
    }
    pendingQuickFixChanges = changes
    quickFixModalOpen = true
  }

  async function applyPendingQuickFixes() {
    if (!workspaceMutationAvailable()) return
    const changes = pendingQuickFixChanges
    if (!changes.length) return
    quickFixModalOpen = false
    await run(async () => {
      let changed = 0
      const currentKey = selectedRow?.key
      await withUndoGroup(`Apply ${changes.length} quick fix(es)`, 'quick_fix', async () => {
        for (const change of changes) {
          const didFix = await applySpriteQuickFix(change)
          if (didFix) changed += 1
        }
      })
      const report = await invoke('validate_workspace', { path: workspace })
      state = { ...state, validation: report }
      if (selectedTable) await loadRows()
      if (currentKey) await chooseRow({ key: currentKey }, { record: false })
      await refreshUndoState()
      log = `Applied ${changed} quick fix${changed === 1 ? '' : 'es'}.`
    })
    pendingQuickFixChanges = []
    selectedIssueIds = {}
  }

  async function previewIssueQuickFixes(fixes) {
    const changes = []
    const seen = new Set()
    for (const { issue, fix } of fixes) {
      const change = await buildSpriteQuickFixChange(issue, fix)
      if (!change || change.before === change.after) continue
      const key = `${change.table}#${change.key}:${change.language}:${change.from}->${change.to}`
      if (seen.has(key)) continue
      seen.add(key)
      changes.push(change)
    }
    return changes
  }

  async function buildSpriteQuickFixChange(issue, fix) {
    const table = tables.find((item) => item.key === issue.table)
    if (!table) return null
    const row = await invoke('get_row', { path: workspace, table: issue.table, key: issue.key })
    if (table.is_format) {
      const next = replaceSpriteName(row.format || '', fix.from, fix.to)
      return {
        table: issue.table,
        key: issue.key,
        language: '',
        isFormat: true,
        fixType: fix.type,
        from: fix.from,
        to: fix.to,
        before: row.format || '',
        after: next
      }
    }
    const language = issue.language || sourceLanguage || selectedLanguage
    const current = row.values?.[language] || ''
    const next = replaceSpriteName(current, fix.from, fix.to)
    return {
      table: issue.table,
      key: issue.key,
      id: row.id || '',
      language,
      isFormat: false,
      fixType: fix.type,
      from: fix.from,
      to: fix.to,
      before: current,
      after: next
    }
  }

  function closeQuickFixModal() {
    quickFixModalOpen = false
    pendingQuickFixChanges = []
  }

  async function applySpriteQuickFix(change) {
    if (!workspaceMutationAvailable()) return
    const row = await invoke('get_row', { path: workspace, table: change.table, key: change.key })
    if (change.isFormat) {
      const current = row.format || ''
      const next = replaceSpriteName(current, change.from, change.to)
      if (next === current) return false
      await invoke('update_format_row', {
        path: workspace,
        table: change.table,
        key: change.key,
        newKey: change.key,
        value: next
      })
      invalidateCompletionItems()
      return true
    }
    const current = row.values?.[change.language] || ''
    const next = replaceSpriteName(current, change.from, change.to)
    if (next === current) return false
    await invoke('update_translator_cell', {
      path: workspace,
      table: change.table,
      key: change.key,
      newKey: change.key,
      id: row.id || change.id || '',
      language: change.language,
      value: next
    })
    invalidateCompletionItems()
    return true
  }

  function replaceSpriteName(value, from, to) {
    return (value || '').replace(/<sprite\b[^>]*\bname\s*=\s*(["']?)([^"'\s>]+)\1[^>]*>/g, (tag, quote, name) => {
      if (name !== from) return tag
      const prefix = tag.slice(0, tag.indexOf(name))
      const suffix = tag.slice(tag.indexOf(name) + name.length)
      return `${prefix}${to}${suffix}`
    })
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

  function handleEditorSplitterKeydown(event) {
    const step = event.shiftKey ? 32 : 8
    if (event.key === 'ArrowLeft') {
      event.preventDefault()
      rightWidth = Math.min(640, rightWidth + step)
    } else if (event.key === 'ArrowRight') {
      event.preventDefault()
      rightWidth = Math.max(320, rightWidth - step)
    } else if (event.key === 'Home') {
      event.preventDefault()
      rightWidth = 320
    } else if (event.key === 'End') {
      event.preventDefault()
      rightWidth = 640
    }
  }

  function beginEditorResize(event) {
    event.currentTarget.focus()
    resizePane('right', event)
  }

  async function openEditorContext() {
    if (!selectedRow) return
    editorContextOpen = true
    await tick()
    editorContextDialog?.focus()
  }

  async function closeEditorContext() {
    editorContextOpen = false
    await tick()
    editorContextTrigger?.focus()
  }

  function filterIssues(issues, searchText) {
    const q = (searchText || '').trim().toLowerCase()
    return (issues || []).filter((issue) => {
      if (issue.code === 'unused_key') return false
      if (!q) return true
      return issueSearchText(issue).includes(q)
    })
  }

  function issueId(issue) {
    return [
      issue.severity || '',
      issue.code || '',
      issue.message || '',
      issue.table || '',
      issue.key || '',
      issue.file || '',
      issue.languageLabel || issue.language || '',
      issue.span?.join(':') || ''
    ].join('|')
  }

  function toggleIssueSelection(issue, checked) {
    const id = issueId(issue)
    selectedIssueIds = { ...selectedIssueIds, [id]: checked }
    if (!checked) {
      delete selectedIssueIds[id]
      selectedIssueIds = { ...selectedIssueIds }
    }
  }

  function setIssueSelection(issues, checked) {
    const next = { ...selectedIssueIds }
    for (const issue of issues) {
      const id = issueId(issue)
      if (checked) next[id] = true
      else delete next[id]
    }
    selectedIssueIds = next
  }

  function groupQuickFixableIssues(group) {
    return (group.items || []).filter((issue) => issueQuickFix(issue))
  }

  function groupIssuesByFixType(issues) {
    const map = new Map()
    for (const issue of issues || []) {
      const fix = issueQuickFix(issue)
      if (!fix) continue
      if (!map.has(fix.type)) map.set(fix.type, { type: fix.type, items: [] })
      map.get(fix.type).items.push(issue)
    }
    return [...map.values()].sort((a, b) => a.type.localeCompare(b.type))
  }

  function allIssuesSelected(issues) {
    const fixable = groupQuickFixableIssues({ items: issues })
    return !!fixable.length && fixable.every((issue) => selectedIssueIds[issueId(issue)])
  }

  function fixTypeLabel(type) {
    return (type || 'quick_fix').replaceAll('_', ' ')
  }

  function mergeLanguageIssues(issues) {
    const groups = new Map()
    for (const issue of issues || []) {
      const key = [
        issue.severity || '',
        issue.code || '',
        issue.message || '',
        issue.table || '',
        issue.key || '',
        issue.file || '',
        issue.span?.join(':') || ''
      ].join('\u0001')
      if (!groups.has(key)) {
        groups.set(key, {
          ...issue,
          languages: [],
          issues: []
        })
      }
      const group = groups.get(key)
      group.issues.push(issue)
      if (issue.language && !group.languages.includes(issue.language)) {
        group.languages.push(issue.language)
      }
    }
    return [...groups.values()].map((issue) => ({
      ...issue,
      language: issue.languages.length === 1 ? issue.languages[0] : '',
      languageLabel: issue.languages.length ? issue.languages.join(', ') : ''
    }))
  }

  function issueSearchText(issue) {
    return [
      issue.severity,
      issue.code,
      issue.message,
      issue.table,
      issue.key,
      issue.language,
      issue.languageLabel,
      issue.file
    ].filter(Boolean).join(' ').toLowerCase()
  }

  function summarizeIssues(issues) {
    return {
      all: issues.length,
      error: issues.filter((issue) => issue.severity === 'error').length,
      warning: issues.filter((issue) => issue.severity === 'warning').length,
      info: issues.filter((issue) => issue.severity === 'info').length
    }
  }

  function groupIssues(issues, groupBy, sortBy) {
    const map = new Map()
    for (const issue of sortIssues(issues, sortBy)) {
      const key = issueGroupKey(issue, groupBy)
      if (!map.has(key)) {
        map.set(key, {
          key,
          title: issueGroupTitle(key, groupBy),
          items: []
        })
      }
      map.get(key).items.push(issue)
    }
    return [...map.values()].sort((a, b) => issueGroupOrder(a, b, groupBy)).map((group) => ({
      ...group,
      codeGroups: groupIssuesByCode(group.items)
    }))
  }

  function groupIssuesByCode(issues) {
    const map = new Map()
    for (const issue of issues) {
      const key = issue.code || 'unknown'
      if (!map.has(key)) map.set(key, { key, title: key, items: [] })
      map.get(key).items.push(issue)
    }
    return [...map.values()].sort((a, b) => a.title.localeCompare(b.title, undefined, { numeric: true, sensitivity: 'base' }))
  }

  function sortIssues(issues, sortBy) {
    const severityRank = { error: 0, warning: 1, info: 2 }
    return [...issues].sort((a, b) => {
      if (sortBy === 'severity') {
        return (severityRank[a.severity] ?? 9) - (severityRank[b.severity] ?? 9) || compareIssueField(a, b, 'table') || compareIssueField(a, b, 'key') || compareIssueField(a, b, 'code')
      }
      return compareIssueField(a, b, sortBy) || compareIssueField(a, b, 'severity') || compareIssueField(a, b, 'table') || compareIssueField(a, b, 'key')
    })
  }

  function compareIssueField(a, b, field) {
    return String(a[field] || '').localeCompare(String(b[field] || ''), undefined, { numeric: true, sensitivity: 'base' })
  }

  function issueGroupKey(issue, groupBy) {
    if (groupBy === 'location') return issue.table || issue.file || 'workspace'
    return issue[groupBy] || 'none'
  }

  function issueGroupTitle(key, groupBy) {
    if (groupBy === 'severity') {
      if (key === 'error') return 'Errors'
      if (key === 'warning') return 'Warnings'
      if (key === 'info') return 'Info'
    }
    if (groupBy === 'location') return key === 'workspace' ? 'Workspace' : key
    if (groupBy === 'code') return key === 'none' ? 'No code' : key
    if (groupBy === 'language') return key === 'none' ? 'No language' : key
    return key
  }

  function issueGroupOrder(a, b, groupBy) {
    if (groupBy === 'severity') {
      const order = { error: 0, warning: 1, info: 2 }
      return (order[a.key] ?? 9) - (order[b.key] ?? 9)
    }
    return a.title.localeCompare(b.title, undefined, { numeric: true, sensitivity: 'base' })
  }

  function toggleIssueGroup(key) {
    collapsedIssueGroups = { ...collapsedIssueGroups, [key]: !collapsedIssueGroups[key] }
  }

  function setAllIssueGroups(collapsed) {
    collapsedIssueGroups = Object.fromEntries(issueGroups.map((group) => [group.key, collapsed]))
  }
</script>

<svelte:window
  on:keydown|capture={handleInputLayerEventCapture}
  on:pointerdown|capture={handleInputLayerEventCapture}
  on:wheel|capture={handleInputLayerEventCapture}
  on:click={handleWindowClick}
  on:keydown={handleGlobalKeydown}
/>

<NotificationStack
  {notifications}
  persistentNotice={gitignoreNotice}
  persistentBusy={gitignoreNoticeSaving}
  on:remove={(event) => removeNotification(event.detail)}
  on:confirmPersistent={confirmGitignoreNotice}
/>

{#if jsonCompletion}
  <div
    class="json-autocomplete-menu"
    data-input-layer={jsonCompletion.layer}
    role="listbox"
    tabindex="-1"
    aria-label="JSON path suggestions"
    style={`left:${jsonCompletion.position.left}px;top:${jsonCompletion.position.top}px;width:${jsonCompletion.position.width}px`}
    on:pointerdown|preventDefault|stopPropagation
  >
    <div class="json-autocomplete-heading">
      <div>
        <strong>JSON references</strong>
        <small>{activeJsonCompletionOptions.length} {activeJsonCompletionOptions.length === 1 ? 'suggestion' : 'suggestions'}</small>
      </div>
      <span>{jsonCompletion.context.completed.length ? `json.${jsonCompletion.context.completed.join('.')}.` : 'json.'}</span>
    </div>
    <div id="json-autocomplete-options" class="json-autocomplete-options">
      {#each activeJsonCompletionOptions as option, index (option.segment)}
        <button
          id={`json-autocomplete-option-${index}`}
          type="button"
          role="option"
          aria-selected={index === jsonCompletionIndex}
          aria-posinset={index + 1}
          aria-setsize={activeJsonCompletionOptions.length}
          class:active={index === jsonCompletionIndex}
          on:click={() => chooseJsonCompletion(option)}
        >
          <div class="json-autocomplete-option-title">
            <strong>{option.numeric ? `[${option.segment}]` : option.segment}{option.leaf ? '' : '.'}</strong>
            <span class="json-autocomplete-kind">{option.leaf ? 'value' : option.numeric ? 'array' : 'branch'}</span>
          </div>
          <span>{jsonCompletionDescription(option)}</span>
        </button>
      {:else}
        <div class="combo-empty" aria-live="polite">{completionItemsLoaded && jsonFilesLoaded ? 'No JSON paths match this segment.' : 'Loading workspace JSON…'}</div>
      {/each}
    </div>
    <div class="json-autocomplete-hint"><span><kbd>↑</kbd><kbd>↓</kbd> navigate</span><span><kbd>Enter</kbd> select</span><span><kbd>Esc</kbd> close</span></div>
  </div>
{/if}

{#if aiOperation}
  <div class="ai-operation-backdrop" data-input-layer="aiOperation" role="presentation">
    <div
      class="ai-operation-dialog"
      role="dialog"
      aria-modal="true"
      aria-labelledby="ai-operation-title"
      aria-describedby="ai-operation-detail"
      tabindex="-1"
      bind:this={aiOperationDialog}
    >
      <div class="ai-operation-orbit" aria-hidden="true">
        <span></span>
        <b>AI</b>
      </div>
      <div class="ai-operation-copy">
        <small>AI action in progress</small>
        <h2 id="ai-operation-title">{aiOperation.title}</h2>
        <p id="ai-operation-detail">{aiOperation.detail}</p>
      </div>
      <div class="ai-operation-progress" role="progressbar" aria-label="AI request progress">
        <span></span>
      </div>
      <div class="ai-operation-meta">
        <span>{aiOperation.provider}</span>
        <span>{aiOperation.model}</span>
      </div>
      <p class="ai-operation-lock-note">Other actions are temporarily locked. Keep Lokate open until this request finishes.</p>
    </div>
  </div>
{/if}

<main class:translator={role === 'translator'} class:rail-collapsed={railCollapsed} class:workspace-write-locked={workspaceWritesLocked} data-input-layer="app">
  {#if commandPaletteOpen}
    <div class="modal-backdrop command-palette-backdrop" data-input-layer="commandPalette" role="presentation" on:pointerdown={closeCommandPalette}>
      <div
        class="command-palette"
        role="dialog"
        aria-modal="true"
        aria-label="Command palette"
        tabindex="-1"
        on:pointerdown|stopPropagation
      >
        <div class="command-palette-search">
          <input
            bind:this={commandPaletteInput}
            value={commandPaletteQuery}
            placeholder="Search commands, refs, JSON, sprites, tables, rows"
            aria-label="Search commands"
            role="combobox"
            aria-autocomplete="list"
            aria-expanded="true"
            aria-controls="command-palette-results"
            aria-activedescendant={filteredCommandPaletteItems.length ? `command-option-${commandPaletteIndex}` : undefined}
            on:input={handleCommandPaletteInput}
            on:keydown={handleCommandPaletteKeydown}
          />
          <kbd>Ctrl/Cmd K</kbd>
        </div>
        <div class="command-palette-tabs" role="tablist" aria-label="Command categories">
          {#each commandPaletteCategories as category}
            <button
              class:active={commandPaletteCategory === category.id}
              role="tab"
              aria-selected={commandPaletteCategory === category.id}
              on:click={() => setCommandPaletteCategory(category.id)}
              disabled={!category.count}
            >
              <span>{category.label}</span>
              <b>{category.count}</b>
            </button>
          {/each}
        </div>
        <div id="command-palette-results" class="command-palette-results" bind:this={commandPaletteResults} bind:clientHeight={commandPaletteResultsHeight} role="listbox" aria-label="Commands" on:scroll={handleCommandPaletteResultsScroll}>
          {#if filteredCommandPaletteItems.length}
            <div class="command-palette-virtual" style={`height: ${commandPaletteVirtualHeight}px`}>
              <div class="command-palette-window" style={`transform: translateY(${commandPaletteVisibleOffset}px)`}>
                {#each commandPaletteVisibleItems as command, visibleIndex (command.id)}
                  {@const index = commandPaletteVisibleStartIndex + visibleIndex}
                  {@const previewParts = commandPreviewParts(command)}
                  <button
                    id={`command-option-${index}`}
                    class="command-palette-item"
                    class:active={index === commandPaletteIndex}
                    class:disabled={command.disabled}
                    disabled={command.disabled}
                    role="option"
                    aria-selected={index === commandPaletteIndex}
                    on:click={() => runCommandPaletteItem(command)}
                  >
                    <span class="command-palette-label">
                      <strong>{command.label}</strong>
                    </span>
                    <span class="command-palette-preview" aria-hidden={!previewParts.length}>
                      {#each previewParts as part}
                        {#if part.kind === 'sprite'}
                          <span class={`rich-sprite ${part.classes}`} style={part.style} title={part.name}>{part.sprite ? '' : `:${part.name}:`}</span>
                        {:else}
                          <span class={part.classes} style={part.style}>{part.text}</span>
                        {/if}
                      {/each}
                    </span>
                    {#if command.shortcut}<kbd>{command.shortcut}</kbd>{/if}
                  </button>
                {/each}
              </div>
            </div>
          {:else}
            <div class="command-palette-empty">
              <strong>No commands found</strong>
              <span>Try an action, tab, reference, JSON path, sprite, table, row, or recent workspace.</span>
            </div>
          {/if}
        </div>
      </div>
    </div>
  {/if}

  {#if externalCsvDecisionOpen}
    <div class="modal-backdrop nested-backdrop" data-input-layer="externalCsvDecision" role="presentation" on:wheel|preventDefault|stopPropagation on:pointerdown|stopPropagation on:click|stopPropagation>
      <div bind:this={externalCsvDecisionDialog} class="nested-modal external-csv-decision" role="dialog" aria-modal="true" aria-labelledby="external-csv-decision-title" aria-describedby="external-csv-decision-description" tabindex="-1" on:wheel|stopPropagation on:pointerdown|stopPropagation>
        <div class="modal-header">
          <div>
            <h2 id="external-csv-decision-title">Save this row before opening the CSV?</h2>
            <p id="external-csv-decision-description">{selectedTable}#{selectedRow?.key} has changes that are not in the CSV yet.</p>
          </div>
          <button on:click={() => (externalCsvDecisionOpen = false)}>Close</button>
        </div>
        <div class="external-csv-decision-copy">
          <Icon name="file" size={20} />
          <p>Save the draft first, discard it, or keep editing in Lokate. External editing makes this workspace read-only until you reload the CSV.</p>
        </div>
        <div class="modal-actions external-csv-decision-actions">
          <button class="primary" on:click={saveAndOpenExternalCsv}>Save &amp; open</button>
          <button on:click={discardAndOpenExternalCsv}>Discard &amp; open</button>
          <button on:click={() => (externalCsvDecisionOpen = false)}>Cancel</button>
        </div>
      </div>
    </div>
  {/if}

  {#if refreshConfirmationOpen}
    <div class="modal-backdrop nested-backdrop" data-input-layer="refreshConfirmation" role="presentation" on:wheel|preventDefault|stopPropagation on:pointerdown|stopPropagation on:click|stopPropagation>
      <div bind:this={refreshConfirmationDialog} class="nested-modal external-csv-decision refresh-confirmation" role="dialog" aria-modal="true" aria-labelledby="refresh-confirmation-title" aria-describedby="refresh-confirmation-description" tabindex="-1" on:keydown={handleRefreshConfirmationKeydown} on:wheel|stopPropagation on:pointerdown|stopPropagation>
        <div class="modal-header">
          <div>
            <h2 id="refresh-confirmation-title">Discard unsaved work and refresh?</h2>
            <p id="refresh-confirmation-description">
              {pendingRefreshTarget?.scope === 'table' ? pendingRefreshTarget.table : 'This workspace'} has unsaved {refreshDraftDescription(pendingRefreshDrafts)}.
            </p>
          </div>
          <button on:click={() => closeRefreshConfirmation()}>Close</button>
        </div>
        <div class="external-csv-decision-copy">
          <Icon name="refresh" size={20} />
          <p>Refreshing replaces those drafts with the latest canonical files on disk. This cannot be undone.</p>
        </div>
        <div class="modal-actions external-csv-decision-actions">
          <button class="danger" on:click={confirmContextualRefresh}>Discard &amp; refresh</button>
          <button class="primary" on:click={() => closeRefreshConfirmation()}>Keep editing</button>
        </div>
      </div>
    </div>
  {/if}

  {#if starterWorkspaceOpen}
    <div
      class="modal-backdrop starter-workspace-backdrop"
      data-input-layer="starterWorkspace"
      role="presentation"
      on:wheel|preventDefault|stopPropagation
      on:pointerdown|stopPropagation
      on:click={(event) => { if (event.target === event.currentTarget) closeStarterWorkspaceDialog() }}
    >
      <div
        bind:this={starterWorkspaceDialog}
        class="nested-modal starter-workspace-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="starter-workspace-title"
        aria-describedby="starter-workspace-description"
        aria-busy={starterWorkspaceCreating}
        tabindex="-1"
        on:keydown={handleStarterWorkspaceKeydown}
        on:wheel|stopPropagation
        on:pointerdown|stopPropagation
        on:click|stopPropagation
      >
        <form class="starter-workspace-form-shell" on:submit|preventDefault={createStarterWorkspace}>
          <div class="modal-header starter-workspace-header">
            <div>
              <h2 id="starter-workspace-title">Create a starter workspace</h2>
              <p id="starter-workspace-description">Choose a name and location. Lokate will add a small, ready-to-edit example project.</p>
            </div>
            <button
              class="starter-workspace-close"
              type="button"
              aria-label="Close create workspace dialog"
              title="Close"
              on:click={closeStarterWorkspaceDialog}
              disabled={starterWorkspaceCreating}
            >
              <Icon name="close" />
            </button>
          </div>

          <div class="create-panel starter-workspace-form">
            <label class="starter-workspace-field">
              <span>Workspace name</span>
              <input
                bind:this={starterWorkspaceNameInput}
                bind:value={starterWorkspaceName}
                aria-invalid={!!starterWorkspaceError && !starterWorkspaceName.trim()}
                aria-describedby="starter-workspace-name-help starter-workspace-error"
                autocomplete="off"
                spellcheck="false"
                disabled={starterWorkspaceCreating}
              />
              <small id="starter-workspace-name-help">This becomes a new folder. Existing folders are never overwritten.</small>
            </label>

            <div class="starter-workspace-field">
              <span>Location</span>
              <div class="starter-parent-picker">
                <code title={starterWorkspaceParent}>{starterWorkspaceParent || 'No parent folder selected'}</code>
                <button type="button" on:click={chooseStarterWorkspaceParent} disabled={starterWorkspaceCreating}>Choose folder</button>
              </div>
            </div>

            <section class="starter-template-summary" aria-labelledby="starter-template-summary-title">
              <div class="starter-template-heading">
                <div>
                  <strong id="starter-template-summary-title">Pocket Garden example</strong>
                  <span>Everything needed to explore the localization flow.</span>
                </div>
                <b>1 practice string</b>
              </div>
              <dl>
                <div><dt>Languages</dt><dd>English → Vietnamese</dd></div>
                <div><dt>Content</dt><dd>Two small CSV tables</dd></div>
                <div><dt>Syntax</dt><dd>Placeholder, JSON reference, and styled text</dd></div>
                <div><dt>Try first</dt><dd>Translate <code>ready_to_grow</code>, then validate</dd></div>
              </dl>
            </section>

            {#if starterWorkspaceError}
              <div id="starter-workspace-error" class="starter-workspace-error" role="alert">
                <strong>Workspace not created</strong>
                <span>{starterWorkspaceError}</span>
              </div>
            {/if}
          </div>

          <div class="modal-actions starter-workspace-actions">
            <button type="button" on:click={closeStarterWorkspaceDialog} disabled={starterWorkspaceCreating}>Cancel</button>
            <button class="primary" type="submit" disabled={starterWorkspaceCreating || !starterWorkspaceName.trim() || !starterWorkspaceParent}>
              {starterWorkspaceCreating ? 'Creating workspace…' : 'Create workspace'}
            </button>
          </div>
        </form>
      </div>
    </div>
  {/if}

  {#if newTableDialogOpen}
    <div
      class="modal-backdrop new-table-backdrop"
      data-input-layer="newTable"
      role="presentation"
      on:wheel|preventDefault|stopPropagation
      on:pointerdown|stopPropagation
      on:click={(event) => { if (event.target === event.currentTarget) closeNewTableDialog() }}
    >
      <div
        bind:this={newTableDialog}
        class="create-modal new-table-modal"
        role="dialog"
        aria-modal="true"
        aria-labelledby="new-table-title"
        aria-describedby="new-table-description"
        aria-busy={newTableSubmitting}
        tabindex="-1"
        on:keydown={handleNewTableDialogKeydown}
        on:wheel|stopPropagation
        on:pointerdown|stopPropagation
        on:click|stopPropagation
      >
        <form class="new-table-form-shell" on:submit|preventDefault={submitNewTable}>
        <div class="modal-header new-table-header">
          <div>
            <h2 id="new-table-title">New table</h2>
            <p id="new-table-description">Create the source CSV and register it in <code>loc.json</code> in one step.</p>
          </div>
          <button type="button" class="icon-button new-table-close" aria-label="Close create table dialog" title="Close" on:click={closeNewTableDialog} disabled={newTableSubmitting}>
            <Icon name="close" />
          </button>
        </div>

        <div class="create-panel new-table-form">
          <fieldset class="new-table-kind">
            <legend>Table type</legend>
            <div class="new-table-kind-options" role="group" aria-label="Table type">
              <button type="button" class:active={newTableKind === 'translator'} aria-pressed={newTableKind === 'translator'} on:click={() => selectNewTableKind('translator')} disabled={newTableSubmitting}>
                <Icon name="languages" size={18} />
                <span><strong>Translation</strong><small>Key, ID, and every workspace language</small></span>
                <em>Editor</em>
              </button>
              <button type="button" class:active={newTableKind === 'format'} aria-pressed={newTableKind === 'format'} on:click={() => selectNewTableKind('format')} disabled={newTableSubmitting}>
                <Icon name="formats" size={18} />
                <span><strong>Format</strong><small>Key and reusable format expression</small></span>
                <em>Formats</em>
              </button>
            </div>
          </fieldset>

          <div class="new-table-section-heading">
            <strong>Name and files</strong>
            <small>Paths stay editable after Lokate suggests them from the table key.</small>
          </div>
          <div class="new-table-grid">
            <label class="new-table-key-field">
              <span>Table key</span>
              <input
                bind:this={newTableKeyInput}
                value={newTableKey}
                on:input={handleNewTableKeyInput}
                placeholder="items"
                autocomplete="off"
                spellcheck="false"
                aria-invalid={newTableErrorField === 'key'}
                aria-describedby={`new-table-key-help${newTableErrorField === 'key' ? ' new-table-error' : ''}`}
                disabled={newTableSubmitting}
              />
              <small id="new-table-key-help">Case-insensitive reference alias, for example <code>[items#item_name]</code>.</small>
            </label>

            <label>
              <span>Source CSV</span>
              <input bind:this={newTablePathInput} value={newTablePath} on:input={handleNewTablePathInput} placeholder={newTableKind === 'format' ? 'format/items.csv' : 'translator/items.csv'} autocomplete="off" spellcheck="false" aria-invalid={newTableErrorField === 'path'} aria-describedby={newTableErrorField === 'path' ? 'new-table-source-help new-table-error' : 'new-table-source-help'} disabled={newTableSubmitting} />
              <small id="new-table-source-help">A new workspace-relative file. Existing files are never overwritten.</small>
            </label>

            <div class="new-table-output-control">
              <button
                type="button"
                class="new-table-output-toggle"
                role="switch"
                aria-checked={newTableOutputEnabled}
                aria-controls="new-table-output-path"
                on:click={toggleNewTableOutput}
                disabled={newTableSubmitting}
              >
                <span class="new-table-toggle-track" aria-hidden="true"><span></span></span>
                <span class="new-table-output-copy"><strong>Generated output</strong><small>Add an output path for Generate.</small></span>
              </button>
              {#if newTableOutputEnabled}
                <label id="new-table-output-path">
                  <span>Output CSV</span>
                  <input bind:this={newTableOutputInput} value={newTableOutput} on:input={handleNewTableOutputInput} placeholder="final/items.csv" autocomplete="off" spellcheck="false" aria-invalid={newTableErrorField === 'output'} aria-describedby={newTableErrorField === 'output' ? 'new-table-output-help new-table-error' : 'new-table-output-help'} disabled={newTableSubmitting} />
                  <small id="new-table-output-help">This file is created later when you run Generate.</small>
                </label>
              {/if}
            </div>
          </div>

          <div class="new-table-result-preview" aria-live="polite">
            <span>Creates</span>
            <code>{newTablePath || (newTableKind === 'format' ? 'format/<key>.csv' : 'translator/<key>.csv')}</code>
            <b aria-hidden="true">+</b>
            <code>loc.json → {newTableKey.trim() || '<key>'}</code>
          </div>

          <details class="new-table-advanced" bind:open={newTableAdvancedOpen}>
            <summary>
              <span>Advanced <small>Style and normalized link metadata</small></span>
              <Icon name="chevron-down" size={14} />
            </summary>
            <div class="new-table-advanced-content">
              <label class="new-table-style-field">
                <span>Generated style <em>optional</em></span>
                <select bind:value={newTableStyle} disabled={newTableSubmitting}>
                  <option value="">No configured style</option>
                  {#each allStyles as style}
                    <option value={style.name}>{style.name}</option>
                  {/each}
                </select>
                <small>Apply one style from <code>style.json</code> during generation.</small>
              </label>

              {#if newTableKind === 'translator'}
                <section class="new-table-link-settings" aria-labelledby="new-table-linkable-title">
                  <label class="check-row new-table-check">
                    <input type="checkbox" bind:checked={newTableLinkableEnabled} disabled={newTableSubmitting} />
                    <span id="new-table-linkable-title"><strong>Normalized link target</strong><small>Allow generated relationship data to point to rows in this table.</small></span>
                  </label>
                  {#if newTableLinkableEnabled}
                    <div class="new-table-grid advanced-grid">
                      <label>
                        <span>Target type</span>
                        <input bind:this={newTableLinkableTypeInput} bind:value={newTableLinkableType} placeholder="item" autocomplete="off" spellcheck="false" aria-invalid={newTableErrorField === 'linkableType'} aria-describedby={newTableErrorField === 'linkableType' ? 'new-table-error' : undefined} disabled={newTableSubmitting} />
                      </label>
                    </div>
                  {/if}
                </section>
              {:else}
                <section class="new-table-link-settings" aria-labelledby="new-table-link-source-title">
                  <label class="check-row new-table-check">
                    <input type="checkbox" bind:checked={newTableLinkSourceEnabled} disabled={newTableSubmitting} />
                    <span id="new-table-link-source-title"><strong>Normalized link source</strong><small>Extract relationships using the first number in each format-row key.</small></span>
                  </label>
                  {#if newTableLinkSourceEnabled}
                    <div class="new-table-grid advanced-grid">
                      <label>
                        <span>Source type</span>
                        <input bind:this={newTableLinkSourceTypeInput} bind:value={newTableLinkSourceType} placeholder="item" autocomplete="off" spellcheck="false" aria-invalid={newTableErrorField === 'linkSourceType'} aria-describedby={newTableErrorField === 'linkSourceType' ? 'new-table-error' : undefined} disabled={newTableSubmitting} />
                      </label>
                    </div>
                  {/if}
                </section>
              {/if}
            </div>
          </details>

          {#if newTableError}
            <div id="new-table-error" class="new-table-error" role="alert" tabindex="-1">
              <strong>Table not created</strong>
              <span>{newTableError}</span>
            </div>
          {/if}
        </div>

        <div class="modal-actions new-table-actions">
          <span>Next: {newTableKind === 'format' ? 'add the first format' : 'add the first string'} in {newTableKind === 'format' ? 'Formats' : 'Editor'}</span>
          <div>
            <button type="button" on:click={closeNewTableDialog} disabled={newTableSubmitting}>Cancel</button>
            <button class="primary" type="submit" disabled={newTableSubmitting || !newTableKey.trim() || !newTablePath.trim()}>
              {newTableSubmitting ? 'Creating table…' : `Create ${newTableKind === 'format' ? 'format' : 'translation'} table`}
            </button>
          </div>
        </div>
        </form>
      </div>
    </div>
  {/if}

  <header>
    <div class="brand">
      <span class="brand-mark">L</span>
      <strong>Lokate</strong>
    </div>
    {#if state}
      <button class="workspace-identity" on:click={() => switchTab('home')} title={openedWorkspacePath}>
        <span>{openedWorkspaceName}</span>
        <small>{workspaceRoleLabel()}</small>
      </button>
      <button
        class="icon-button workspace-refresh"
        class:refreshing
        aria-label={refreshActionLabel}
        aria-busy={refreshing}
        title={workspaceWritesLocked ? 'Finish external CSV editing before refreshing' : refreshActionLabel}
        on:click={requestContextualRefresh}
        disabled={busy || workspaceWritesLocked}
      >
        <Icon name="refresh" />
      </button>
    {:else}
      <span class="workspace-empty-label">No workspace open</span>
    {/if}
    <div class="nav-history" aria-label="Navigation and edit history">
      <button class="icon-button" aria-label="Back" title="Back" on:click={() => goNavigationHistory(-1)} disabled={!canNavigateBack}><Icon name="chevron-left" /></button>
      <button class="icon-button" aria-label="Forward" title="Forward" on:click={() => goNavigationHistory(1)} disabled={!canNavigateForward}><Icon name="chevron-right" /></button>
      {#if undoState.can_undo}
        <button class="icon-button" aria-label="Undo" title={workspaceWritesLocked ? 'Undo is unavailable during external CSV editing' : undoSummaryLabel(undoState.undo) || 'Undo'} on:click={() => performUndoRedo('undo')} disabled={workspaceWritesLocked}><Icon name="undo" /></button>
      {/if}
      {#if undoState.can_redo}
        <button class="icon-button" aria-label="Redo" title={workspaceWritesLocked ? 'Redo is unavailable during external CSV editing' : undoSummaryLabel(undoState.redo) || 'Redo'} on:click={() => performUndoRedo('redo')} disabled={workspaceWritesLocked}><Icon name="redo" /></button>
      {/if}
    </div>
    <div class="header-spacer"></div>
    <button class="command-trigger" on:click={openCommandPalette} aria-label="Open command palette">
      <Icon name="search" />
      <span>Search or run a command</span>
      <kbd>Ctrl K</kbd>
    </button>
    {#if state}
      <div class="seg role-switcher" role="group" aria-label="Workspace role">
        <button class:active={role === 'developer'} aria-pressed={role === 'developer'} on:click={() => { role = 'developer'; selectedRow = null; switchTab(tab) }}>Developer</button>
        <button class:active={role === 'translator'} aria-pressed={role === 'translator'} on:click={() => { role = 'translator'; selectedRow = null; switchTab('editor') }}>Translator</button>
      </div>

      {#if externalCsvEdit}
        <div class="external-csv-status" role="status" aria-live="polite" title={externalCsvEdit.relative_path}>
          <span class="external-csv-status-file">
            <Icon name="file" />
            <span>
              <small>Editing externally · Lokate read-only</small>
              <strong>{externalCsvEdit.file_name}</strong>
            </span>
          </span>
          {#if externalCsvEditError}
            <span class="external-csv-status-error" role="alert" title={externalCsvEditError}>{externalCsvEditError}</span>
          {/if}
          <button on:click={reopenExternalCsv} disabled={busy}>Reopen CSV</button>
          <button
            class="primary external-csv-finish"
            on:click={finishExternalCsvEdit}
            disabled={busy}
            aria-label={externalCsvEditError ? 'Try reload' : 'I closed the CSV — Reload'}
          >{externalCsvEditError ? 'Try reload' : 'I closed the CSV — Reload'}</button>
        </div>
      {:else if tab === 'editor'}
        <button class="primary contextual-action" on:click={startCreateKey} disabled={!workspace || !selectedTable || workspaceWritesLocked}>
          New string
        </button>
      {:else if tab === 'changes' && role === 'developer'}
        <button class="primary contextual-action" on:click={openPublishModal} disabled={!workspace || workspaceWritesLocked}>Publish release</button>
      {:else if tab === 'issues'}
        <button class="primary contextual-action" on:click={validate} disabled={!workspace}>Run validation</button>
      {:else if tab === 'home'}
        <button class="primary contextual-action" on:click={() => switchTab('editor')}>Continue editing</button>
      {/if}

      {#if role === 'developer'}
        <button class="generate-action" on:click={() => generate(false)} disabled={!workspace || busy || workspaceWritesLocked}>Generate</button>
      {/if}

      <details class="workspace-actions" data-dropdown bind:this={workspaceActions} on:toggle={handleWorkspaceActionsToggle}>
        <summary aria-label="Workspace actions">Workspace</summary>
        <div class="workspace-actions-menu">
          <button on:click={validate}>Validate workspace</button>
          <button on:click={analyzeRefs}>Inspect references</button>
          {#if role === 'developer'}
            <button on:click={importLanguagePackage} disabled={workspaceWritesLocked}>Import package</button>
            <button on:click={mergeAllPackages} disabled={workspaceWritesLocked}>Merge all packages</button>
            {#if issueSummary.error}
              <button class="danger" title={`${issueSummary.error} validation error(s) will be included in generated output.`} on:click={() => generate(true)} disabled={workspaceWritesLocked}>
                Generate despite errors
              </button>
            {/if}
          {:else}
            <button on:click={exportLanguagePackage} disabled={!activeTable?.is_translator}>Export my language</button>
          {/if}
          <div class="workspace-menu-divider" role="separator"></div>
          <button class="workspace-open-option" on:click={openNewWorkspaceFromMenu} disabled={workspaceWritesLocked}>
            <strong>Open new workspace</strong>
            <span>Choose a workspace folder</span>
          </button>
          <details class="recent-workspace-disclosure">
            <summary aria-label="Open recent workspace">
              <span>
                <strong>Open recent workspace</strong>
                <small>Switch to another project</small>
              </span>
              <b>{recentWorkspaceOptions.length}</b>
            </summary>
            <div class="recent-workspace-options">
              {#each recentWorkspaceOptions as recent}
                <button on:click={() => openRecentWorkspaceFromMenu(recent)} title={recent} disabled={workspaceWritesLocked}>
                  <strong>{workspaceName(recent)}</strong>
                  <span>{recent}</span>
                </button>
              {:else}
                <p>No other recent workspaces.</p>
              {/each}
            </div>
          </details>
        </div>
      </details>
    {/if}
    {#if busy}<span class="chip busy-chip" role="status" aria-live="polite">Working…</span>{/if}
  </header>

  <FocusRail
    activeTab={tab}
    {role}
    workspaceOpen={!!state}
    collapsed={railCollapsed}
    issueCount={issueSummary.all || 0}
    issueErrorCount={issueSummary.error || 0}
    reviewCount={staleState?.stale?.length || 0}
    onNavigate={navigateFromRail}
    onReview={refreshChanges}
    onToggleCollapse={toggleFocusRail}
  />

  <div class="app-canvas">
  {#if tab === 'home'}
    <section class="page-panel home-panel">
      {#if state}
        <div class="home-hero workspace-hero">
          <div>
            <h1>{openedWorkspaceName}</h1>
            <p>Keep translations moving, resolve quality issues, and publish with confidence.</p>
          </div>
          <div class="hero-actions">
            <button class="primary" on:click={() => switchTab('editor')}>Continue {role === 'translator' ? 'translating' : 'editing'}</button>
            <button on:click={refreshChanges}>Review changes</button>
          </div>
        </div>

        <div class="workspace-health" aria-label="Workspace status">
          <button on:click={() => switchTab('editor')}>
            <span>Languages</span>
            <strong>{state.languages?.length || 0}</strong>
            <small>{state.source_language || 'No source'} is the source</small>
          </button>
          <button on:click={() => switchTab('editor')}>
            <span>String tables</span>
            <strong>{sourceTables.length}</strong>
            <small>{tables.reduce((total, table) => total + Number(table.rows || 0), 0)} total keys</small>
          </button>
          <button class:attention={issueSummary.all} on:click={() => switchTab('issues')}>
            <span>Quality</span>
            <strong>{issueSummary.all || 0}</strong>
            <small>{issueSummary.all ? `${issueSummary.error || 0} errors need attention` : 'No known issues'}</small>
          </button>
          <button class:attention={staleState?.stale?.length} on:click={refreshChanges}>
            <span>Review queue</span>
            <strong>{staleState?.stale?.length || 0}</strong>
            <small>{staleState ? 'stale translations' : 'Open review to scan'}</small>
          </button>
        </div>

        <div class="home-grid workspace-home-grid">
          <section class="next-steps">
            <div class="section-heading">
              <h2>What would you like to do?</h2>
            </div>
            <button class="goal-row primary-goal" on:click={() => switchTab('editor')}>
              <span class="goal-number">1</span>
              <span><strong>{role === 'translator' ? 'Translate strings' : 'Edit source strings'}</strong><small>Find a table, choose a key, and work in context.</small></span>
              <b>Open</b>
            </button>
            <button class="goal-row" on:click={() => switchTab('issues')}>
              <span class="goal-number">2</span>
              <span><strong>Resolve quality issues</strong><small>Fix placeholders, missing values, and broken references.</small></span>
              <b>{issueSummary.all || 'Check'}</b>
            </button>
            <button class="goal-row" on:click={refreshChanges}>
              <span class="goal-number">3</span>
              <span><strong>Review changes</strong><small>Compare edits, review AI drafts, and prepare a release.</small></span>
              <b>{staleState?.stale?.length || 'Review'}</b>
            </button>
            {#if role === 'developer'}
              <button class="goal-row" on:click={openPublishModal} disabled={workspaceWritesLocked}>
                <span class="goal-number">4</span>
                <span><strong>Publish a release</strong><small>Create a versioned snapshot when the workspace is ready.</small></span>
                <b>Publish</b>
              </button>
            {/if}
          </section>

          <section class="workspace-details">
            <div class="section-heading">
              <h2>Current project</h2>
            </div>
            <dl>
              <div><dt>Location</dt><dd title={openedWorkspacePath}>{openedWorkspacePath}</dd></div>
              <div><dt>Mode</dt><dd>{workspaceRoleLabel()}</dd></div>
              <div><dt>Source language</dt><dd>{state.source_language || 'Not set'}</dd></div>
            </dl>
            <div class="workspace-detail-actions">
              <button on:click={openCommandPalette}>Find anything</button>
              <button on:click={() => switchTab('settings')}>Workspace settings</button>
              <button on:click={chooseWorkspace}>Switch workspace</button>
            </div>
          </section>
        </div>
      {:else}
        <div class="home-hero welcome-hero">
          <div>
            <h1>Ship every language with confidence.</h1>
            <p>Create a working starter or open an existing workspace to edit strings, check quality, review changes, and publish releases.</p>
          </div>
          <div class="hero-actions">
            <button bind:this={starterWorkspaceTrigger} class="primary" on:click={openStarterWorkspaceDialog}>Create starter workspace</button>
            <button on:click={chooseWorkspace}>Open existing workspace</button>
          </div>
        </div>

        <div class="getting-started-flow" aria-label="Lokate workflow">
          <div><span>1</span><strong>Create or open</strong><small>Start fresh or choose your localization workspace.</small></div>
          <div><span>2</span><strong>Edit</strong><small>Translate strings with source context.</small></div>
          <div><span>3</span><strong>Review</strong><small>Check issues and changed content.</small></div>
          <div><span>4</span><strong>Publish</strong><small>Generate outputs and version a release.</small></div>
        </div>

        <div class="home-grid welcome-grid">
          <section>
            <div class="section-heading">
              <h2>Open an existing workspace</h2>
            </div>
            <div class="home-open-row">
              <input class="workspace" aria-label="Workspace path" placeholder="D:\Projects\game\localization" bind:value={workspace} />
              <button on:click={() => openWorkspace()} disabled={!workspace}>Open</button>
            </div>
            <p class="supporting-copy">Choose a folder containing <code>language.json</code> and <code>loc.json</code>.</p>
          </section>

          <section>
            <div class="section-heading">
              <h2>Recent workspaces</h2>
            </div>
            {#if recentWorkspaces.length}
              <div class="recent-workspace-list">
                {#each recentWorkspaces as recent}
                  <div class="recent-workspace-row">
                    <button on:click={() => openWorkspace(recent)}>
                      <strong>{workspaceName(recent)}</strong>
                      <span>{recent}</span>
                    </button>
                    <button aria-label={`Remove ${workspaceName(recent)} from recent workspaces`} on:click={() => forgetRecentWorkspace(recent)}>Remove</button>
                  </div>
                {/each}
              </div>
            {:else}
              <div class="empty-state compact">
                <strong>No recent workspaces yet</strong>
                <p>Your recently opened projects will appear here.</p>
              </div>
            {/if}
          </section>
        </div>
      {/if}
    </section>
  {:else if tab === 'editor' || tab === 'formats'}
    <section class="layout focus-editor-layout" class:formats-layout={tab === 'formats'} class:table-browser-open={tableBrowserOpen} class:has-selection={!!selectedRow} class:has-bulk-selection={multiStringSelectionActive} class:string-selection-dragging={!!stringSelectionDrag?.moved} style={layoutStyle}>
      <aside class="table-browser-pane" class:open={tableBrowserOpen}>
        <div class="pane-title">
          <span>{tab === 'formats' ? 'Format groups' : 'Tables'}</span>
          <div class="row-actions">
            <em>{visibleTables.length}</em>
            <button class="icon-button table-browser-close" aria-label="Close table browser" title="Close table browser" on:click={() => (tableBrowserOpen = false)}><Icon name="chevron-left" /></button>
          </div>
        </div>
        <div class="table-search">
          <input bind:this={tableSearchInput} aria-label={tab === 'formats' ? 'Search format groups' : 'Search string tables'} placeholder={tab === 'formats' ? 'Find a format group' : 'Search tables, source, output'} bind:value={tableQuery} />
        </div>
        <div class="table-browser-list">
          {#each tableCategories as group}
            <button class="category-title" aria-expanded={!collapsedCategories[group.category]} on:click={() => toggleCategory(group.category)}>
              <span>
                <Icon name={collapsedCategories[group.category] ? 'chevron-right' : 'chevron-down'} size={14} />
                {group.category}
              </span>
              <em>{group.tables.length}</em>
            </button>
            {#if !collapsedCategories[group.category]}
              <div class="category-items" role="listbox" aria-label={`${group.category} tables`} tabindex="-1" on:keydown={handleArrowScopeKeydown}>
                {#each group.tables as table}
                  <button class="table" data-arrow-item role="option" aria-selected={table.key === selectedTable} style={`--level: ${tableDepth(table)}`} class:active={table.key === selectedTable} on:click={() => chooseTable(table)} on:contextmenu={(event) => openTableContextMenu(event, table)}>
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
          {:else}
            <div class="empty-state compact pane-empty-state">
              <strong>{tableQuery ? 'No matching tables' : tab === 'formats' ? 'No format groups yet' : 'No string tables yet'}</strong>
              <p>{tableQuery ? 'Try a broader search.' : 'Create a table to begin this workspace.'}</p>
            </div>
          {/each}
        </div>
        <div class="table-browser-footer">
          <button
            class="new-table-action"
            aria-haspopup="dialog"
            disabled={!workspace || role !== 'developer' || workspaceWritesLocked || busy}
            title={role !== 'developer' ? 'Switch to Developer mode to create tables' : workspaceWritesLocked ? 'Close the externally edited CSV before creating a table' : busy ? 'Wait for the current action to finish' : 'Create a new translation or format table'}
            on:click={openNewTableDialog}
          >
            <span>New table</span>
            <small>{role !== 'developer' ? 'Developer mode required' : workspaceWritesLocked ? 'External CSV is open' : tab === 'formats' ? 'Format preset' : 'Translation preset'}</small>
          </button>
        </div>
      </aside>

      <button class="splitter table-browser-splitter" aria-label="Resize table pane" on:pointerdown={(event) => resizePane('left', event)}></button>

      <section class="grid-pane">
        <div class="toolbar" class:without-language={tab === 'formats'}>
          <button class="table-browser-trigger" aria-expanded={tableBrowserOpen} on:click={() => (tableBrowserOpen = !tableBrowserOpen)}>
            <span>{tab === 'formats' ? 'Format groups' : 'Tables'}</span>
            <strong>{selectedTable || 'Choose'}</strong>
          </button>
          {#if tab === 'editor'}
            <div class="row-search-control">
              <div class="row-selection-toolbar">
                <input
                  type="checkbox"
                  aria-label={filteredRows.length ? `Select all ${filteredRows.length} visible strings` : 'Select visible strings'}
                  title="Select visible strings"
                  checked={allVisibleStringsSelected}
                  disabled={!filteredRows.length}
                  use:setIndeterminate={someVisibleStringsSelected}
                  on:change={(event) => toggleVisibleStringSelection(event.currentTarget.checked)}
                />
                {#if selectedStringRowCount}
                  <button class="selection-count" title="Clear selected strings" on:click={clearStringRowSelection}>{selectedStringRowCount} selected</button>
                {/if}
              </div>
              <input bind:this={rowSearchInput} aria-label="Search strings" placeholder="Search rows" bind:value={query} />
            </div>
          {:else}
            <input bind:this={rowSearchInput} aria-label="Search formats" placeholder="Find a format" bind:value={query} />
          {/if}
          {#if tab === 'editor'}
            <label class="language-select language-picker">
              <span>Language</span>
              <select aria-label="Translation language" value={selectedLanguage} on:change={(event) => setSelectedLanguage(event.currentTarget.value)}>
                {#each languages as language}
                  <option value={language}>{language}</option>
                {/each}
              </select>
            </label>
            <label class="language-select string-filter-picker">
              <span>Filter</span>
              <select aria-label="String filter" bind:value={stringRowFilter}>
                <option value="all">All strings</option>
                <option value="missing">Missing localization ({missingStringRowCount})</option>
                <option value="session">Changed this session ({changedSessionStringRowCount})</option>
                <option value="dynamic">Dynamic ({dynamicStringRowCount})</option>
              </select>
            </label>
          {/if}
          <span class="count" aria-label={`${filteredRows.length} of ${rows.length} entries`}>{filteredRows.length}/{rows.length}</span>
          <div class="toolbar-actions">
            <button class="toolbar-action open-csv-action" on:click={requestOpenActiveCsv} disabled={!workspace || !selectedTable || !activeTable?.path || workspaceWritesLocked || busy} title={activeTable?.path ? `Open ${activeTable.path} in the default CSV editor` : 'This table has no source CSV'}>
              <Icon name="file" />
              <span>Open CSV</span>
            </button>
            <button class="toolbar-action" on:click={startCreateKey} disabled={!workspace || !selectedTable || workspaceWritesLocked}>{tab === 'formats' ? 'New format' : 'New string'}</button>
          </div>
        </div>
        <div class="grid" role="listbox" aria-label={tab === 'formats' ? 'Formats' : 'Localization strings'} tabindex="-1" on:keydown={handleArrowScopeKeydown}>
          {#each filteredRows as row}
            <div class="string-row-shell" data-string-row-key={row.key} class:batch-selected={!!selectedStringRowIds[row.key]}>
              <button
                class="row"
                data-arrow-item
                role="option"
                aria-selected={tab === 'editor' ? !!selectedStringRowIds[row.key] : selectedRow?.key === row.key}
                class:active={selectedRow?.key === row.key && (tab !== 'editor' || !!selectedStringRowIds[row.key])}
                title={tab === 'editor' ? 'Click to select. Ctrl-click toggles; Shift-click selects a range.' : undefined}
                on:pointerdown={(event) => { if (tab === 'editor') beginStringRowSelectionDrag(event, row) }}
                on:click={(event) => tab === 'editor' ? handleStringRowSelectionClick(event, row) : chooseRow(row)}
                on:dblclick={() => editRowFromGrid(row)}
                on:contextmenu={(event) => openRowContextMenu(event, row)}
              >
                <span class="string-key-line">
                  <code>{row.key}</code>
                  {#if row.is_dynamic}<span class="dynamic-key-badge">Dynamic</span>{/if}
                </span>
                <span class="syntax-line">
                  {#each syntaxParts(row.target || row.source) as part}
                    <mark class="syntax-{part.type}">{part.value}</mark>
                  {/each}
                </span>
              </button>
            </div>
          {:else}
            <div class="empty-state compact pane-empty-state">
              {#if tab === 'editor' && !query && stringRowFilter !== 'all'}
                <strong>No strings match this filter</strong>
                <p>{stringRowFilter === 'missing' ? 'Every language cell in this table has localization content.' : 'No English edits or newly added strings are active in this session.'}</p>
              {:else}
                <strong>{query ? 'No matching strings' : tab === 'formats' ? 'No formats to show' : 'No strings to show'}</strong>
                <p>{query ? 'Try a different search term.' : selectedTable ? 'Create the first entry for this table.' : 'Choose a table to browse its strings.'}</p>
              {/if}
            </div>
          {/each}
        </div>
      </section>

      <input
        type="range"
        class="splitter editor-splitter"
        aria-label="Translation details width"
        aria-valuetext={`${rightWidth} pixels`}
        title="Drag left or right to resize translation details"
        min="320"
        max="640"
        step="8"
        value={rightWidth}
        on:input={(event) => (rightWidth = Number(event.currentTarget.value))}
        on:pointerdown={beginEditorResize}
        on:keydown={handleEditorSplitterKeydown}
      />

      <aside class="inspector focus-editor">
        <div class="pane-title">
          <span>{multiStringSelectionActive ? 'Bulk actions' : tab === 'formats' ? 'Format details' : 'Translation details'}</span>
          {#if multiStringSelectionActive}
            <div class="row-actions">
              <em>{selectedStringRowCount} selected</em>
              <button on:click={clearStringRowSelection}>Clear</button>
            </div>
          {:else if selectedRow}
            <div class="row-actions">
              <em>{isFormatTable ? 'format' : languageShortName(selectedLanguage)}</em>
              <button bind:this={editorContextTrigger} aria-haspopup="dialog" on:click={openEditorContext}>AI</button>
              <button on:click={startEditRow} disabled={!canEditText}>Edit</button>
              {#if !isFormatTable}
                <button class="danger" on:click={deleteSelectedRow} disabled={!canEditStructure}>Delete</button>
              {/if}
            </div>
          {/if}
        </div>
        {#if multiStringSelectionActive}
          <div class="bulk-string-workspace">
            <section class="bulk-selection-summary" aria-labelledby="bulk-selection-title">
              <div>
                <h2 id="bulk-selection-title">{selectedStringRowCount} strings ready for a batch</h2>
                <p>Review the exact rows and target scope before creating drafts or changing canonical files.</p>
              </div>
              <dl>
                <div><dt>Table</dt><dd>{selectedTable}</dd></div>
                <div><dt>Rows</dt><dd>{selectedStringRowCount}</dd></div>
                <div><dt>Target cells</dt><dd>{bulkAiCells.length}</dd></div>
              </dl>
            </section>

            <section class="bulk-entry-properties" aria-labelledby="bulk-entry-properties-title">
              <div class="bulk-section-heading">
                <div>
                  <h3 id="bulk-entry-properties-title">Entry properties</h3>
                  <p>Apply canonical row settings to the entire selection. Changes save immediately.</p>
                </div>
              </div>
              <div class="entry-property-list">
                <label class="entry-property-row" class:read-only={!canEditStructure}>
                  <input
                    type="checkbox"
                    checked={selectedDynamicStringRowCount === selectedStringRowCount}
                    use:setIndeterminate={selectedDynamicStringRowsMixed}
                    aria-checked={selectedDynamicStringRowsMixed ? 'mixed' : selectedDynamicStringRowCount === selectedStringRowCount ? 'true' : 'false'}
                    disabled={!canEditStructure || busy}
                    on:change={setSelectedRowsDynamicFromCheckbox}
                  />
                  <span>
                    <strong>Dynamic</strong>
                    <small>Include selected keys in generated dynamic metadata.</small>
                  </span>
                  <em>{selectedDynamicStringRowCount}/{selectedStringRowCount}</em>
                </label>
                {#if activeTable?.is_linkable}
                  <label class="entry-property-row" class:read-only={!canEditStructure}>
                    <input
                      type="checkbox"
                      checked={selectedLinkStringRowCount === selectedStringRowCount}
                      use:setIndeterminate={selectedLinkStringRowsMixed}
                      aria-checked={selectedLinkStringRowsMixed ? 'mixed' : selectedLinkStringRowCount === selectedStringRowCount ? 'true' : 'false'}
                      disabled={!canEditStructure || busy}
                      on:change={setSelectedRowsLinkFromCheckbox}
                    />
                    <span>
                      <strong>Link target</strong>
                      <small>Allow generated relationship data to reference selected keys.</small>
                    </span>
                    <em>{selectedLinkStringRowCount}/{selectedStringRowCount}</em>
                  </label>
                {/if}
              </div>
            </section>

            <section class="bulk-ai-workspace" aria-labelledby="bulk-ai-title">
              <div class="bulk-section-heading">
                <div>
                  <h3 id="bulk-ai-title">Generate AI drafts</h3>
                  <p>Drafts stay pending until you review and keep them in Review.</p>
                </div>
              </div>
              <div class="bulk-ai-controls">
                <label>
                  <span>Model</span>
                  <select bind:value={aiModel} title="AI model">
                    {#each aiModelOptions as option}
                      <option value={option.id}>{option.label}</option>
                    {/each}
                  </select>
                </label>
                <label>
                  <span>Translate to</span>
                  <select value={bulkLanguageScope} on:change={(event) => setBulkLanguageScope(event.currentTarget.value)} disabled={!bulkTargetLanguages.length}>
                    {#each bulkTargetLanguages as language}
                      <option value={language}>{language}</option>
                    {/each}
                    {#if bulkTargetLanguages.length > 1}
                      <option value="*">All target languages</option>
                    {/if}
                  </select>
                </label>
              </div>
              <div class="bulk-ai-scope">
                <span>{bulkSelectedLanguages.length} language{bulkSelectedLanguages.length === 1 ? '' : 's'}</span>
                <span>{bulkAiCells.length} target cell{bulkAiCells.length === 1 ? '' : 's'}</span>
                {#if bulkAiCells.length !== bulkRequestableAiCellCount}
                  <span>{bulkAiCells.length - bulkRequestableAiCellCount} already pending</span>
                {/if}
              </div>
              <div class="bulk-ai-actions">
                <button on:click={showBulkAiContext} disabled={!bulkAiCells.length || busy}>Preview context</button>
                <button class="primary" on:click={generateAiForSelectedStrings} disabled={!bulkRequestableAiCellCount || busy}>
                  {bulkRequestableAiCellCount ? `Generate ${bulkRequestableAiCellCount} draft${bulkRequestableAiCellCount === 1 ? '' : 's'}` : 'Drafts already pending'}
                </button>
              </div>
              {#if bulkContextPreview}
                <details class="ai-context-preview bulk-context-preview" open>
                  <summary>Representative effective context</summary>
                  <p>This is the first selected row in {bulkSelectedLanguages[0]}; workspace context and language policy are shared across the batch.</p>
                  <pre>{bulkContextPreview}</pre>
                </details>
              {/if}
            </section>

            <section class="bulk-selected-rows" aria-labelledby="bulk-selected-rows-title">
              <div class="bulk-section-heading">
                <div>
                  <h3 id="bulk-selected-rows-title">Selected strings</h3>
                  <p>Remove a row here or update the selection in the list.</p>
                </div>
                <span>{selectedStringRowCount}</span>
              </div>
              <div class="bulk-selected-row-list">
                {#each selectedStringRows as row}
                  <button class="bulk-selected-row" aria-label={`Remove ${row.key} from selection`} title={`Remove ${row.key} from selection`} on:click={() => removeStringRowFromSelection(row)}>
                    <span>
                      <code>{row.key}</code>
                      <small>{row.target || row.source || 'No source text'}</small>
                    </span>
                    <Icon name="close" size={14} />
                  </button>
                {/each}
              </div>
            </section>

            <section class="bulk-danger-zone" aria-labelledby="bulk-delete-title">
              <div>
                <h3 id="bulk-delete-title">Delete selected strings</h3>
                <p>Removes the selected keys from the canonical table. The successful deletes are grouped into one Undo action.</p>
              </div>
              <button class="danger" on:click={deleteSelectedStrings} disabled={!canEditStructure || busy}>Delete {selectedStringRowCount}</button>
            </section>
          </div>
        {:else if selectedRow}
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
          {#if !isFormatTable}
            <section class="entry-properties-panel" aria-labelledby="entry-properties-title">
              <div class="entry-properties-heading">
                <strong id="entry-properties-title">Entry properties</strong>
                <small>Saved immediately</small>
              </div>
              <div class="entry-property-list">
                <label class="entry-property-row" class:read-only={!canEditStructure}>
                  <input
                    type="checkbox"
                    checked={!!selectedRow.is_dynamic}
                    disabled={!canEditStructure || busy}
                    on:change={setSelectedRowDynamic}
                  />
                  <span>
                    <strong>Dynamic</strong>
                    <small>Include this key in generated dynamic metadata.</small>
                  </span>
                  <em>{selectedRow.is_dynamic ? 'On' : 'Off'}</em>
                </label>
                {#if activeTable?.is_linkable}
                  <label class="entry-property-row" class:read-only={!canEditStructure}>
                    <input
                      type="checkbox"
                      checked={!!selectedRow.is_link}
                      disabled={!canEditStructure || busy}
                      on:change={setSelectedRowLink}
                    />
                    <span>
                      <strong>Link target</strong>
                      <small>Allow generated relationship data to reference this key.</small>
                    </span>
                    <em>{selectedRow.is_link ? 'Linked' : 'Excluded'}</em>
                  </label>
                {/if}
              </div>
            </section>
          {/if}
          {#if isFormatTable}
            <details class="inspector-details compact-details">
              <summary><span>File and maintenance</span><small>Advanced</small></summary>
              <div class="inspector-details-body">
                <div class="table-info" role="button" tabindex="0" aria-label="Format file actions" on:click={(event) => activeTable && openTableContextMenu(event, activeTable)} on:keydown={handleTableInfoKeydown} on:contextmenu={(event) => activeTable && openTableContextMenu(event, activeTable)}>
                  <span>Format file</span>
                  <code>{activeTable?.path || '-'}</code>
                  {#if activeTable?.output}
                    <span>Generated output</span>
                    <code>{activeTable.output}</code>
                  {/if}
                </div>
                <button class="danger" on:click={deleteSelectedRow} disabled={!canEditStructure}>Delete format</button>
              </div>
            </details>
          {:else}
            <div class="table-info" role="button" tabindex="0" aria-label="Source file actions" on:click={(event) => activeTable && openTableContextMenu(event, activeTable)} on:keydown={handleTableInfoKeydown} on:contextmenu={(event) => activeTable && openTableContextMenu(event, activeTable)}>
              <span>Source file</span>
              <code>{activeTable?.path || '-'}</code>
              {#if activeTable?.output}
                <span>Final output</span>
                <code>{activeTable.output}</code>
              {/if}
            </div>
          {/if}
          <div class="field-label label-row">
            <span>{isFormatTable ? 'Template' : 'Source'}</span>
            {#if sourceHasReferences}
              <button on:click={startEditRow} disabled={!canEditText}>Edit source</button>
            {/if}
          </div>
          <div class="source-editor" class:readonly={sourceHasReferences}>
            <pre class="syntax-block editor-highlight" style={sourceHasReferences ? '' : `transform: translate(${-editorScrollLeft}px, ${-editorScrollTop}px)`}>{#each syntaxParts(draftValue) as part}<mark class="syntax-{part.type}" class:clickable-ref={part.ref || part.asset} title={sourcePartTitle(part)} on:dblclick={(event) => { if (part.ref || part.asset) { event.stopPropagation(); openSourcePart(part) } }}>{part.value}</mark>{/each}</pre>
            {#if !sourceHasReferences}
              <textarea bind:value={draftValue} on:input={() => refreshPreview()} on:keydown={(event) => handleReferenceAliasKeydown(event, async (value) => { draftValue = value; await refreshPreview() })} on:scroll={syncEditorScroll} on:dblclick={handleInspectorSourceDblClick} spellcheck="false" disabled={!canEditText}></textarea>
            {/if}
          </div>

          <div class="field-label label-row">
            <span>{isFormatTable ? 'Preview' : 'Rendered'}</span>
            <div class="rendered-controls">
              {#if stylizePreviewPair}
                <div class="language-pills stylize-preview-toggle" role="toolbar" aria-label="Stylized preview" tabindex="-1" on:keydown={handleArrowScopeKeydown}>
                  <button data-arrow-item class:active={!stylizedPreviewEnabled} title={`Preview as ${stylizePreviewPair.plain.key}`} on:click={() => setStylizedPreview(false)}>Plain</button>
                  <button data-arrow-item class:active={stylizedPreviewEnabled} title={`Preview as ${stylizePreviewPair.styled.key}`} on:click={() => setStylizedPreview(true)}>Stylized</button>
                </div>
              {/if}
              <label class="language-select render-language-select">
                <span>Preview language</span>
                <select aria-label="Preview language" value={activeRenderLanguage} on:change={(event) => setRenderLanguage(event.currentTarget.value)}>
                  {#each renderLanguages as language}
                    <option value={language}>{language}</option>
                  {/each}
                </select>
              </label>
            </div>
          </div>
          <div class="rendered rich-text">
            {#each renderedParts as part}
              {#if part.kind === 'sprite'}
                <span class={`rich-sprite ${part.classes}`} style={part.style} title={part.name} role="button" tabindex="0" on:dblclick={() => openSpriteReference(part.name)} on:keydown={(event) => handleSpriteReferenceKeydown(event, part.name)}>{part.sprite ? '' : `:${part.name}:`}</span>
              {:else}
                <span class={part.classes} style={part.style}>{part.text}</span>
              {/if}
            {/each}
          </div>

          <div class="field-label">{isFormatTable ? 'Test arguments' : 'Format'}</div>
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
                      {#if part.kind === 'sprite'}
                        <span class={`rich-sprite ${part.classes}`} style={part.style} title={part.name} role="button" tabindex="0" on:dblclick={() => openSpriteReference(part.name)} on:keydown={(event) => handleSpriteReferenceKeydown(event, part.name)}>{part.sprite ? '' : `:${part.name}:`}</span>
                      {:else}
                        <span class={part.classes} style={part.style}>{part.text}</span>
                      {/if}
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

          <div class="actions">
            <button class="primary" on:click={saveTranslation} disabled={!canEditText || workspaceWritesLocked}>{isFormatTable ? 'Save format' : 'Save translation'}</button>
          </div>
        {:else}
          <div class="empty-state">
            <strong>{tab === 'formats' ? 'Choose a format to begin' : 'No string selected'}</strong>
            <p>{tab === 'formats' ? 'Select a format from the middle list, or create a new reusable format.' : 'Select a string to edit its translation, preview the result, and inspect references.'}</p>
          </div>
        {/if}
      </aside>
    </section>
  {:else if tab === 'changes'}
    <section class="page-panel changes-panel">
      <div class="changes-toolbar">
        <div class="changes-titleline">
          <div>
            <h1>Review</h1>
            <p>Focus on content that needs a decision, then publish when it is ready.</p>
          </div>
          <div class="review-summary" aria-label="Review status">
            <span class="review-state" class:ready={staleState?.initialized}>
              <i aria-hidden="true"></i>
              {staleState?.initialized ? 'History ready' : 'History setup needed'}
            </span>
            <span class="review-volume">
              <strong>{releaseDiffResult?.rows_changed ?? changeGridRows.length}</strong> keys
              <i aria-hidden="true">·</i>
              <strong>{releaseDiffResult?.cells_changed ?? staleChangedCells.length}</strong> cells
            </span>
            {#if staleState?.stale?.length}
              <span class="review-signal warning">{staleState.stale.length} stale</span>
            {/if}
            {#if staleState?.missing?.length}
              <span class="review-signal warning">{staleState.missing.length} missing</span>
            {/if}
            {#if changedPendingAiDrafts.length}
              <span class="review-signal">{changedPendingAiDrafts.length} draft{changedPendingAiDrafts.length === 1 ? '' : 's'}</span>
            {/if}
          </div>
        </div>
        <div class="changes-actions">
          {#if releases.length}
            <label class="release-picker">
              <span>Compare</span>
              <select bind:value={selectedRelease} on:change={(event) => selectRelease(event.currentTarget.value)}>
                <option value="">Working scan</option>
                {#each releases as release}
                  <option value={release.version}>{release.version}</option>
                {/each}
              </select>
            </label>
          {/if}
          <button on:click={refreshChanges} disabled={!workspace}>Refresh</button>
          <details class="review-activity" data-dropdown on:toggle={handleDropdownToggle}>
            <summary>
              Activity
              {#if undoHistoryItems.length || keyHistoryState?.events?.length}
                <span>{undoHistoryItems.length + (keyHistoryState?.events?.length || 0)}</span>
              {/if}
            </summary>
            <div class="review-activity-panel">
              <div class="review-activity-header">
                <div>
                  <strong>Review activity</strong>
                  <span>Key history and reversible session edits</span>
                </div>
                <button on:click={refreshReviewActivity} disabled={!workspace}>Refresh</button>
              </div>
              <section>
                <div class="review-activity-section-title">
                  <div>
                    <strong>Selected key</strong>
                    <span>{activeDiffRow ? `${activeDiffRow.table}#${activeDiffRow.key}` : 'Choose a row to inspect its history'}</span>
                  </div>
                  {#if keyHistoryState?.events?.length}
                    <b>{keyHistoryState.events.length}</b>
                  {/if}
                </div>
                <div class="review-activity-list">
                  {#each (keyHistoryState?.events || []).slice().reverse() as event}
                    <div class="history-event">
                      <strong>{event.event_type}</strong>
                      <span>{event.occurred_at}</span>
                      {#if event.language}<code>{event.language}</code>{/if}
                      {#if event.note}<p>{event.note}</p>{/if}
                    </div>
                  {:else}
                    <div class="empty-row">No key history to show yet.</div>
                  {/each}
                </div>
              </section>
              <section>
                <div class="review-activity-section-title">
                  <div>
                    <strong>Session changes</strong>
                    <span>{undoHistoryItems.length ? `${undoHistoryItems.length} reversible edit${undoHistoryItems.length === 1 ? '' : 's'}` : 'No edits in this session'}</span>
                  </div>
                  <div class="row-actions">
                    {#if undoState.can_undo}
                      <button on:click={() => performUndoRedo('undo')}>Undo</button>
                    {/if}
                    {#if undoState.can_redo}
                      <button on:click={() => performUndoRedo('redo')}>Redo</button>
                    {/if}
                  </div>
                </div>
                <div class="review-activity-list">
                  {#each undoHistoryItems as item}
                    <div class="history-event session-history-event" class:redoable={item.state === 'redoable'}>
                      <strong>{item.transaction.label}</strong>
                      <span>{item.state === 'redoable' ? 'redo' : 'undo'} · {item.transaction.occurred_at}</span>
                      {#if item.transaction.affected?.length}
                        <p>{item.transaction.affected.slice(0, 4).map((affected) => affected.label).join(', ')}{item.transaction.affected.length > 4 ? ' …' : ''}</p>
                      {/if}
                    </div>
                  {:else}
                    <div class="empty-row">Your edits will appear here.</div>
                  {/each}
                </div>
              </section>
            </div>
          </details>
          {#if reviewHasMoreActions}
            <details class="batch-actions" data-dropdown on:toggle={handleDropdownToggle}>
              <summary>More</summary>
              <div>
                {#if !staleState?.initialized}
                  <button on:click={initHistory} disabled={!workspace}>Initialize history</button>
                {/if}
                {#if reviewCanUpdateAll}
                  <button on:click={updateScannedBaseline} disabled={!workspace || busy}>Update all baseline</button>
                {/if}
                {#if staleChangedCells.length}
                  <button on:click={generateAiForChangedStale} disabled={!workspace || busy || workspaceWritesLocked}>Request {staleChangedCells.length} AI update{staleChangedCells.length === 1 ? '' : 's'}</button>
                {/if}
              </div>
            </details>
          {/if}
        </div>
      </div>

      <div class="changes-grid-shell">
        <div class="changes-grid-bar">
          <div>
            <strong>{selectedRelease ? `Diff vs ${selectedRelease}` : 'Working changes'}</strong>
            <span>{changeGridRows.length} key{changeGridRows.length === 1 ? '' : 's'} · {changeGridLanguages.length} language column{changeGridLanguages.length === 1 ? '' : 's'}</span>
          </div>
          <div class="review-filters">
            <label class="review-view-picker">
              <span>View</span>
              <select bind:value={changesMode} on:change={() => { changeGridScrollTop = 0 }}>
                <option value="attention">Needs attention</option>
                <option value="changed">Changed content</option>
                <option value="release" disabled={!selectedRelease}>Release diff</option>
              </select>
            </label>
            <label class="review-status-picker">
              <span>Status</span>
              <select bind:value={changesStatus} on:change={() => { changeGridScrollTop = 0 }}>
                <option value="all">All statuses</option>
                <option value="stale">Stale</option>
                <option value="missing">Missing</option>
                <option value="changed">Changed</option>
                <option value="external">External edit</option>
                <option value="ambiguous">Ambiguous</option>
              </select>
            </label>
            <button
              type="button"
              class="review-expand-toggle"
              class:active={reviewCellsExpanded}
              aria-pressed={reviewCellsExpanded}
              title={reviewCellsExpanded ? 'Return review cells to compact rows' : 'Show complete selectable text in every review cell'}
              on:click={() => { reviewCellsExpanded = !reviewCellsExpanded }}
            >
              Expand cells
            </button>
          </div>
        </div>

        {#if hasReviewSelection || changedPendingAiDrafts.length}
          <div class="review-selection-bar">
            <div class="review-selection-summary">
              {#if hasReviewSelection}
                <strong>Selected</strong>
                {#if selectedAiDrafts.length}<span>{selectedAiDrafts.length} draft{selectedAiDrafts.length === 1 ? '' : 's'}</span>{/if}
                {#if selectedAiCells.length}<span>{selectedAiCells.length} AI request{selectedAiCells.length === 1 ? '' : 's'}</span>{/if}
                {#if selectedBaselineCells.length}<span>{selectedBaselineCells.length} baseline update{selectedBaselineCells.length === 1 ? '' : 's'}</span>{/if}
              {:else}
                <strong>{changedPendingAiDrafts.length} pending AI draft{changedPendingAiDrafts.length === 1 ? '' : 's'}</strong>
              {/if}
            </div>
            <div class="row-actions">
              {#if selectedAiCells.length}
                <button class="primary" on:click={generateAiForSelectedCells} disabled={workspaceWritesLocked}>Request selected</button>
              {/if}
              {#if selectedBaselineCells.length}
                <button class="primary" on:click={markSelectedCurrent} disabled={busy}>Update selected baseline</button>
              {/if}
              {#if selectedAiDrafts.length}
                <button class="primary" on:click={() => keepAiDrafts(selectedAiDrafts)}>Keep selected</button>
                <button class="danger" on:click={() => rejectAiDrafts(selectedAiDrafts)} disabled={workspaceWritesLocked}>Discard selected</button>
              {:else if changedPendingAiDrafts.length}
                <button class="primary" on:click={() => keepAiDrafts(changedPendingAiDrafts)}>Keep all drafts</button>
              {/if}
              {#if hasReviewSelection}
                <button on:click={clearChangeSelections}>Clear selection</button>
              {/if}
            </div>
          </div>
        {/if}

        {#if !releases.length && !selectedRelease}
          <div class="compact-notice">No release snapshot yet. Publish creates the baseline; this grid is showing stale and missing cells for now.</div>
        {/if}
        {#if changesSummary?.external_edits}
          <div class="compact-notice action-notice">
            <span>{changesSummary.external_edits} direct CSV edit{changesSummary.external_edits === 1 ? '' : 's'} detected since Lokate last scanned this workspace.</span>
            <button on:click={updateScannedBaseline} disabled={busy}>Update scanned baseline</button>
          </div>
        {/if}

        <div
          class="language-change-grid"
          class:expanded-cells={reviewCellsExpanded}
          style={`--language-columns: repeat(${Math.max(changeGridLanguages.length, 1)}, var(--change-language-column-width));`}
          bind:clientHeight={changeGridHeight}
          on:scroll={(event) => { changeGridScrollTop = event.currentTarget.scrollTop }}
          role="table"
          aria-label="Changed localization cells"
        >
          <div class="change-language-grid-row change-language-grid-head" role="row">
            <div role="columnheader">Key</div>
            {#each changeGridLanguages as language}
              <div role="columnheader">{language}</div>
            {/each}
          </div>

          {#if changeGridRows.length}
          <div class="change-grid-virtual" class:expanded={reviewCellsExpanded} style={reviewCellsExpanded ? '' : `height: ${changeVirtualWindow.totalHeight}px`}>
            <div class="change-grid-virtual-inner" class:expanded={reviewCellsExpanded} style={reviewCellsExpanded ? '' : `transform: translateY(${changeVirtualWindow.offset}px)`}>
              {#each renderedChangeRows as row}
                <div
                  class="change-language-grid-row"
                  class:active={activeDiffRow?.entry_uid === row.entry_uid}
                  role="row"
                  tabindex="0"
                  on:click={() => selectChangeGridRow(row)}
                  on:keydown={(event) => {
                    if (event.key === 'Enter' || event.key === ' ') {
                      event.preventDefault()
                      selectChangeGridRow(row)
                    }
                  }}
                >
                  <div class="change-key-cell" role="rowheader">
                    <strong>{row.table}#{row.key}</strong>
                    <span>{row.status} · {(row.cells || []).filter((cell) => cell.changed).length}/{changeGridLanguages.length} changed</span>
                    <div class="change-key-actions">
                      <button on:click|stopPropagation={() => openNavigationLocation({ table: row.table, key: row.key, language: sourceLanguage }, true)}>Open</button>
                      {#if draftsForRow(row).length}
                        <button on:click|stopPropagation={() => keepAiDrafts(draftsForRow(row))}>Keep row</button>
                        <button class="danger" on:click|stopPropagation={() => rejectAiDrafts(draftsForRow(row))}>Discard row</button>
                      {/if}
                    </div>
                  </div>

                  {#each changeGridLanguages as language}
                    {@const baseCell = changeGridCell(row, language)}
                    {@const cell = hydratedCell(row, baseCell)}
                    {@const draft = changeGridDraft(row, language)}
                    {@const staleCell = changeGridStaleCell(row, language)}
                    <div
                      class="change-lang-cell"
                      class:changed={cell.changed}
                      class:stale={!!staleCell}
                      class:draft-cell={!!draft}
                      class:ai-candidate={isAiCandidateCell(row, language, draft, staleCell)}
                      class:ai-selected={isSelectedAiCell(row, language)}
                      class:baseline-selected={isSelectedBaselineCell(row, language)}
                      class:selected={!!draft && !!selectedAiDraftIds[draft.draft_id]}
                      data-draft-id={draft?.draft_id}
                      role="cell"
                      tabindex="0"
                      title={draft ? 'AI draft. Click or drag to select this result.' : staleCell ? 'Stale or missing cell. Click to select it for AI translation.' : 'Current value'}
                      on:pointerdown={(event) => beginDraftCellSelection(event, row, draft)}
                      on:click|stopPropagation={() => handleChangeGridCellClick(row, language, draft)}
                      on:keydown={(event) => handleChangeGridCellKeydown(event, row, language, draft)}
                    >
                      <span class="cell-flags">
                        {#if language === sourceLanguage}<b>source</b>{/if}
                        {#if staleCell}<b>{staleCell.reason === 'missing_translation' ? 'missing' : 'stale'}</b>{/if}
                        {#if cell.ambiguous}<b>review</b>{/if}
                        {#if cell.external}<b>external</b>{/if}
                        {#if cell.changed}<b>changed</b>{/if}
                        {#if isSelectedBaselineCell(row, language)}<b>baseline</b>{/if}
                        {#if draft}<b>AI</b>{/if}
                        {#if draft && selectedAiDraftIds[draft.draft_id]}<b>keep</b>{/if}
                        {#if !draft && isSelectedAiCell(row, language)}<b>request</b>{/if}
                      </span>
                      {#if draft}
                        <div class="draft-cell-values">
                          <div>
                            <span>Current</span>
                            <div class="review-selectable-text" role="textbox" aria-label="Current value" aria-readonly="true" tabindex="0" on:pointerdown|stopPropagation on:click|stopPropagation on:keydown|stopPropagation>
                              <pre>{changeGridCurrentValue(cell, draft, staleCell) || '-'}</pre>
                            </div>
                          </div>
                          <div>
                            <span>Draft</span>
                            <div class="review-selectable-text" role="textbox" aria-label="AI draft value" aria-readonly="true" tabindex="0" on:pointerdown|stopPropagation on:click|stopPropagation on:keydown|stopPropagation>
                              <pre>{changeGridCellText(cell, draft) || '-'}</pre>
                            </div>
                          </div>
                        </div>
                      {:else if cell.changed}
                        <div class="draft-cell-values">
                          <div>
                            <span>Before</span>
                            <div class="review-selectable-text" role="textbox" aria-label="Value before change" aria-readonly="true" tabindex="0" on:pointerdown|stopPropagation on:click|stopPropagation on:keydown|stopPropagation>
                              <pre>{cell.old_value ?? cell.old_preview ?? '-'}</pre>
                            </div>
                          </div>
                          <div>
                            <span>Now</span>
                            <div class="review-selectable-text" role="textbox" aria-label="Current value" aria-readonly="true" tabindex="0" on:pointerdown|stopPropagation on:click|stopPropagation on:keydown|stopPropagation>
                              <pre>{changeGridCellText(cell, draft) || '-'}</pre>
                            </div>
                          </div>
                        </div>
                      {:else}
                        <div class="review-selectable-text" role="textbox" aria-label="Current value" aria-readonly="true" tabindex="0" on:pointerdown|stopPropagation on:click|stopPropagation on:keydown|stopPropagation>
                          <pre>{changeGridCellText(cell, draft) || '-'}</pre>
                        </div>
                      {/if}
                      {#if draft}
                        <small>{draft.model} · {draftConfidenceLabel(draft)} · {draftTokenLabel(draft)}</small>
                      {/if}
                      {#if cell.changed || cell.external || cell.ambiguous}
                        <div class="cell-mini-actions" role="group" aria-label="Baseline update actions">
                          <button on:pointerdown|stopPropagation on:keydown|stopPropagation on:click|stopPropagation={() => updateBaselineCell(row, language)} disabled={busy}>Update cell</button>
                          <button on:pointerdown|stopPropagation on:keydown|stopPropagation on:click|stopPropagation={() => toggleBaselineCellSelection(row, language)}>
                            {isSelectedBaselineCell(row, language) ? 'Unselect' : 'Select'}
                          </button>
                        </div>
                      {/if}
                    </div>
                  {/each}
                </div>
              {/each}
            </div>
          </div>
          {:else}
            <div class="change-grid-empty">No changed or stale keys to show. Create a release baseline, then edit source text to build a diff.</div>
          {/if}
        </div>
      </div>

    </section>
  {:else if tab === 'json'}
    <section class="panel asset-panel tool-panel">
      <div class="tool-header">
        <div>
          <h1>Edit reference data</h1>
          <p>Update structured values that localized strings reuse.</p>
        </div>
        <div class="tool-primary-actions">
          {#if selectedJsonKey}
            <span class="tool-status" class:warning={jsonDirty && jsonParseResult.ok} class:error={!jsonParseResult.ok}>
              {jsonParseResult.ok ? (jsonDirty ? 'Unsaved changes' : 'Saved') : 'Fix JSON errors'}
            </span>
          {/if}
          <button class="primary" on:click={saveJsonDraft} disabled={!jsonDirty || !selectedJsonKey || !jsonParseResult.ok || workspaceWritesLocked}>Save changes</button>
        </div>
      </div>
      <div class="asset-layout">
        <aside class="asset-sidebar">
          <div class="tool-section-heading">
            <div><strong>Reference files</strong><small>Choose a file to edit</small></div>
            <span>{filteredJsonFiles.length}</span>
          </div>
          <input bind:this={jsonFileSearchInput} aria-label="Search reference files" placeholder="Find a reference file" bind:value={jsonSearch} />
          <div class="asset-list" role="listbox" aria-label="Reference files" tabindex="-1" on:keydown={handleArrowScopeKeydown}>
            {#each filteredJsonFiles as file}
              <button data-arrow-item role="option" aria-selected={selectedJsonKey === file.key} class:active={selectedJsonKey === file.key} on:click={() => selectJsonFile(file, [], true)}>
                <strong>{file.key}</strong>
                <small>{file.path}</small>
              </button>
            {:else}
              <div class="empty-row">{jsonSearch ? 'No reference files match this search.' : 'This workspace has no reference files.'}</div>
            {/each}
          </div>
        </aside>
        <section class="asset-main">
          {#if selectedJsonFile}
            <div class="tool-work-heading">
              <div>
                <strong>{selectedJsonFile.key}</strong>
                <small>{selectedJsonFile.path}</small>
              </div>
              <details class="tool-overflow" data-dropdown on:toggle={handleDropdownToggle}>
                <summary>Advanced</summary>
                <div>
                  <button on:click={revertJsonDraft} disabled={!jsonDirty}>Discard unsaved changes</button>
                </div>
              </details>
            </div>
            <div class="asset-toolbar json-search-toolbar" role="toolbar" tabindex="-1" on:keydown={handleArrowScopeKeydown}>
              <input bind:this={jsonTextSearchInput} aria-label="Search JSON document" placeholder="Find text or a data path" value={jsonPathSearch} on:input={handleJsonSearchInput} on:keydown={(event) => { if (event.key === 'Enter') { event.preventDefault(); goJsonSearch(event.shiftKey ? -1 : 1) } }} />
              <button data-arrow-item on:click={() => goJsonSearch(-1)} disabled={!jsonSearchMatches.length}>Previous</button>
              <button data-arrow-item on:click={() => goJsonSearch(1)} disabled={!jsonSearchMatches.length}>Next</button>
              <span>{jsonSearchMatches.length ? `${jsonSearchMatchIndex + 1} of ${jsonSearchMatches.length}` : 'No matches'}</span>
            </div>
            <div class="json-document" aria-label="JSON document editor">
              <div class="json-document-title">
                <code>{selectedJsonFile.key}</code>
                <span>{jsonLineCount} line{jsonLineCount === 1 ? '' : 's'}</span>
              </div>
              <div class="json-code-editor">
                <div class="json-line-numbers" aria-hidden="true">
                  <div class="json-line-number-window" style={`transform: translateY(${jsonVisibleGutterTop}px)`}>
                    {#each jsonVisibleLineNumbers as lineNumber}
                      <span class:active={jsonActiveLine === lineNumber}>{lineNumber}</span>
                    {/each}
                  </div>
                </div>
                <div class="json-code-area" bind:clientHeight={jsonEditorHeight}>
                  <div class="json-active-line" style={`top: ${jsonActiveLineTop}px`}></div>
                  <pre class="json-highlight" style={`transform: translate(${-jsonEditorScrollLeft}px, ${jsonVisibleTextTop}px)`}>{#each jsonSyntaxParts(jsonVisibleText) as part}<mark class={`json-token-${part.type}`}>{part.value}</mark>{/each}</pre>
                  <textarea bind:this={jsonEditorTextarea} class="json-text-editor" aria-label={`Edit ${selectedJsonFile.key} JSON`} value={jsonTextDraft} spellcheck="false" on:input={handleJsonTextInput} on:scroll={syncJsonEditorScroll} on:keydown={insertJsonTab} on:keyup={updateJsonActiveLine} on:click={updateJsonActiveLine} on:select={updateJsonActiveLine}></textarea>
                </div>
              </div>
            </div>
            {#if !jsonParseResult.ok}
              <div class="json-error">{jsonParseResult.error}</div>
            {:else if jsonPathSearch}
              <div class="json-hint">{jsonSearchMatches.length ? `Match ${jsonSearchMatchIndex + 1} of ${jsonSearchMatches.length}` : 'No matches'} for <code>{jsonPathSearch}</code></div>
            {:else if jsonNavigationHint}
              <div class="json-hint">{jsonNavigationHint}</div>
            {/if}
          {:else}
            <div class="empty-state">
              <strong>Choose a reference file</strong>
              <p>Select a file from the left to view and edit its structured values.</p>
            </div>
          {/if}
        </section>
      </div>
    </section>
  {:else if tab === 'styles'}
    <section class="panel asset-panel tool-panel style-data-panel">
      <div class="tool-header">
        <div>
          <h1>Edit style data</h1>
          <p>Manage the rich-text definitions that localization strings reuse.</p>
        </div>
        <div class="tool-primary-actions">
          <span class="tool-status" class:warning={styleDirty}>{styleDirty ? 'Unsaved changes' : 'Saved'}</span>
          <button class="primary" on:click={saveStyles} disabled={!styleDirty || !workspace || workspaceWritesLocked}>Save changes</button>
        </div>
      </div>
      <div class="asset-layout style-data-layout">
        <aside class="asset-sidebar style-data-sidebar" class:creating={creatingStyle}>
          <div class="tool-section-heading">
            <div><strong>Styles</strong><small>Definitions in style.json</small></div>
            <div class="style-index-actions">
              <span class="style-index-count">{filteredStyles.length}</span>
              <button on:click={startCreatingStyle} disabled={creatingStyle || workspaceWritesLocked}>New style</button>
            </div>
          </div>
          {#if creatingStyle}
            <form class="style-create-row" on:submit={createStyle}>
              <input bind:this={newStyleNameInput} aria-label="New style name" placeholder="Style name" bind:value={newStyleName} />
              <div>
                <button type="submit" class="primary" disabled={!newStyleName.trim()}>Add</button>
                <button type="button" on:click={cancelCreatingStyle}>Cancel</button>
              </div>
            </form>
          {/if}
          <input bind:this={styleSearchInput} aria-label="Search style definitions" placeholder="Find a style" bind:value={styleSearch} />
          <div class="asset-list style-index-list" role="listbox" aria-label="Style definitions" tabindex="-1" on:keydown={handleArrowScopeKeydown}>
            {#each filteredStyles as item}
              <button data-arrow-item data-style-name={item.name} role="option" aria-selected={selectedStyleName === item.name} class:active={selectedStyleName === item.name} on:click={() => selectStyle(item.name)}>
                <strong>{item.name}</strong>
                <small>{styleConfigText(item.config)}</small>
              </button>
            {:else}
              <div class="empty-row">{styleSearch ? 'No styles match this search.' : 'This workspace has no style definitions.'}</div>
            {/each}
          </div>
        </aside>
        <section class="asset-main style-data-main">
          {#if selectedStyle}
            <div class="tool-work-heading">
              <div>
                <strong>{selectedStyle.name}</strong>
                <small>{styleConfigText(selectedStyle.config)}</small>
              </div>
              <details class="tool-overflow" data-dropdown on:toggle={handleDropdownToggle}>
                <summary>Advanced</summary>
                <div>
                  <button on:click={discardStyleChanges} disabled={!styleDirty}>Discard unsaved changes</button>
                  <button class="danger" on:click={() => deleteStyle(selectedStyle.name)} disabled={workspaceWritesLocked}>Delete style</button>
                </div>
              </details>
            </div>
            <div class="style-definition-editor">
              <section class="style-definition-preview" aria-label={`Preview ${selectedStyle.name}`}>
                <div>
                  <strong>Live preview</strong>
                  <small>Rendered from the current unsaved definition</small>
                </div>
                <p><span>Plain text before</span><b style={selectedStyle.css}>{selectedStyle.name} styled text</b><span>plain text after</span></p>
              </section>

              <div class="style-definition-fields">
                <label>
                  <span>Color</span>
                  <div class="style-color-inputs">
                    <input type="color" aria-label={`Choose color for ${selectedStyle.name}`} value={colorInputValue(selectedStyle.config.color)} on:input={(event) => updateStyleEntry(selectedStyle.name, { color: event.currentTarget.value })} />
                    <input aria-label={`Color value for ${selectedStyle.name}`} value={selectedStyle.config.color || ''} placeholder="#9ce357" spellcheck="false" on:input={(event) => updateStyleEntry(selectedStyle.name, { color: event.currentTarget.value })} />
                  </div>
                  <small>CSS color used by the rich-text renderer.</small>
                </label>
                <label>
                  <span>Size</span>
                  <input value={selectedStyle.config.size || ''} placeholder="100 or 120%" inputmode="decimal" on:input={(event) => updateStyleEntry(selectedStyle.name, { size: event.currentTarget.value })} />
                  <small>Plain numbers are treated as percentages.</small>
                </label>
                <label>
                  <span>Font style flags</span>
                  <input value={selectedStyle.config.style || ''} placeholder="bold,italic" spellcheck="false" on:input={(event) => updateStyleEntry(selectedStyle.name, { style: event.currentTarget.value })} />
                  <div class="style-toggle-row" aria-label="Common font style flags">
                    <button type="button" class:active={styleHasFlag(selectedStyle.config, 'bold')} aria-label={`Toggle bold for ${selectedStyle.name}`} aria-pressed={styleHasFlag(selectedStyle.config, 'bold')} on:click={() => toggleStyleFlag(selectedStyle.name, 'bold')}><strong aria-hidden="true">B</strong><span>Bold</span></button>
                    <button type="button" class:active={styleHasFlag(selectedStyle.config, 'italic')} aria-label={`Toggle italic for ${selectedStyle.name}`} aria-pressed={styleHasFlag(selectedStyle.config, 'italic')} on:click={() => toggleStyleFlag(selectedStyle.name, 'italic')}><em aria-hidden="true">I</em><span>Italic</span></button>
                  </div>
                </label>
              </div>

              <div class="style-markup-fields">
                <label>
                  <span>Opening markup</span>
                  <textarea rows="3" value={selectedStyle.config.start || ''} placeholder="Optional custom opening output" spellcheck="false" on:input={(event) => updateStyleEntry(selectedStyle.name, { start: event.currentTarget.value })}></textarea>
                </label>
                <label>
                  <span>Closing markup</span>
                  <textarea rows="3" value={selectedStyle.config.end || ''} placeholder="Optional custom closing output" spellcheck="false" on:input={(event) => updateStyleEntry(selectedStyle.name, { end: event.currentTarget.value })}></textarea>
                </label>
              </div>

              <div class="style-definition-summary">
                <strong>Definition</strong>
                <code>{styleConfigText(selectedStyle.config)}</code>
              </div>
            </div>
          {:else}
            <div class="empty-state">
              <strong>{allStyles.length ? 'Choose a style definition' : 'No styles configured'}</strong>
              <p>{allStyles.length ? 'Select a style from the left to preview and edit its data.' : 'Create a style to add the first rich-text definition to style.json.'}</p>
              {#if !allStyles.length}<button class="primary" on:click={startCreatingStyle} disabled={workspaceWritesLocked}>New style</button>{/if}
            </div>
          {/if}
        </section>
      </div>
    </section>
  {:else if tab === 'sprites'}
    <section class="panel asset-panel tool-panel sprite-tool-panel">
      <div class="tool-header">
        <div>
          <h1>Find an inline sprite</h1>
          <p>Preview an asset, then copy its tag into a localized string.</p>
        </div>
        <button class="primary" on:click={() => copyTextFromMenu(`<sprite name="${selectedSprite?.name}">`, `Copied sprite tag for ${selectedSprite?.name}`)} disabled={!selectedSprite}>Copy sprite tag</button>
      </div>
      <div class="sprite-browser">
        <div class="tool-search-bar" role="toolbar" tabindex="-1" on:keydown={handleArrowScopeKeydown}>
          <label>
            <span>Sprite name</span>
            <input bind:this={spriteSearchInput} placeholder="Find a sprite by name" bind:value={spriteSearch} />
          </label>
          <span>{filteredSprites.length} result{filteredSprites.length === 1 ? '' : 's'}</span>
        </div>
        <div class="sprite-layout">
          <div class="sprite-grid" role="listbox" tabindex="-1" aria-label="Sprites grid" on:keydown={handleArrowScopeKeydown}>
            {#each filteredSprites as sprite}
              <button class="sprite-card" data-arrow-item role="option" aria-selected={selectedSpriteName === sprite.name} class:active={selectedSpriteName === sprite.name} on:click={() => selectSprite(sprite.name, true)}>
                <span class="sprite-card-preview" style={spritePreviewStyle(sprite, 54)}></span>
                <strong>{sprite.name}</strong>
                <small>{sprite.width} x {sprite.height}</small>
              </button>
            {:else}
              <div class="empty-state">
                <strong>{spriteSearch ? 'No matching sprites' : 'No sprites configured'}</strong>
                <p>{spriteSearch ? 'Try a shorter name or clear the search.' : 'Add a sprite sheet to this workspace to browse inline assets here.'}</p>
              </div>
            {/each}
          </div>
          <aside class="sprite-inspector">
          {#if selectedSprite}
            <div class="sprite-detail">
              <div class="tool-work-heading">
                <div>
                  <strong>{selectedSprite.name}</strong>
                  <small>{selectedSprite.width} × {selectedSprite.height} pixels</small>
                </div>
              </div>
              <div class="sprite-large" style={spritePreviewStyle(selectedSprite, 180)}></div>
              <code class="sprite-tag-preview">{`<sprite name="${selectedSprite.name}">`}</code>
              <details class="tool-advanced-block">
                <summary>Technical details</summary>
                <div class="table-info">
                  <span>Sprite sheet</span><code>{selectedSprite.sheet_path}</code>
                  <span>Image file</span><code>{selectedSprite.image_path}</code>
                  <span>Position</span><code>x {selectedSprite.x}, y {selectedSprite.y}</code>
                  <span>Sprite size</span><code>{selectedSprite.width} × {selectedSprite.height}</code>
                  <span>Sheet size</span><code>{selectedSprite.sheet_width} × {selectedSprite.sheet_height}</code>
                </div>
              </details>
            </div>
          {:else}
            <div class="empty-state">
              <strong>Choose a sprite to preview</strong>
              <p>Select a card to see the full asset and copy its inline tag.</p>
            </div>
          {/if}
          </aside>
        </div>
      </div>
    </section>
  {:else if tab === 'references'}
    <section class="panel tool-panel references-tool-panel">
      <div class="tool-header">
        <div>
          <h1>Trace a string’s connections</h1>
          <p>See what a string uses, where it is reused, and whether any link is broken.</p>
        </div>
      </div>
      <div class="tool-query-card">
        <label for="reference-key-input">
          <span>String to inspect</span>
          <small>Search by table or key</small>
        </label>
        <div class="reference-picker">
          <div class="combo" data-input-layer={referenceKeyOpen ? 'referenceKey' : 'app'} role="presentation" on:keydown={handleReferenceKeyKeydown} on:click|stopPropagation>
            <input id="reference-key-input" bind:this={referenceSearchInput} bind:value={referenceKeyInput} on:focus={() => { referenceKeyOpen = true; referenceKeyIndex = 0 }} on:input={() => { referenceKeyOpen = true; referenceKeyIndex = 0 }} placeholder="Find a string, for example menu#start" />
            {#if referenceKeyOpen}
              <div class="combo-menu" role="listbox" aria-label="Matching strings">
                {#each referenceKeyOptions as item, index}
                  <button role="option" aria-selected={index === referenceKeyIndex} class:active={index === referenceKeyIndex} on:pointermove={() => (referenceKeyIndex = index)} on:click={() => chooseReferenceKeyOption(item)}>
                    <strong>{item.label}</strong>
                    <span>{comboPreviewValue(item)}</span>
                  </button>
                {:else}
                  <div class="combo-empty">No matching strings</div>
                {/each}
              </div>
            {/if}
          </div>
          <button on:click={() => selectedRow && loadReferenceDetails({ table: selectedTable, key: selectedRow.key })} disabled={!selectedRow}>Use current string</button>
          <button class="primary" on:click={() => loadReferenceDetails(parseSourceRef(referenceKeyInput))} disabled={!workspace || !referenceKeyInput.trim()}>Inspect connections</button>
        </div>
        <details class="tool-overflow reference-query-overflow" data-dropdown on:toggle={handleDropdownToggle}>
          <summary>Advanced</summary>
          <div>
            <button on:click={analyzeRefs} disabled={!workspace}>Refresh reference index</button>
          </div>
        </details>
      </div>
      {#if rowRefs}
        <div class="reference-result-heading">
          <div>
            <h2>Connections for {rowRefs.key}</h2>
          </div>
          <div class="reference-summary">
            <span><b>{rowRefs.outgoing.length}</b> uses</span>
            <span><b>{rowRefs.incoming.length}</b> used by</span>
            <span class:bad={rowRefs.broken.length}><b>{rowRefs.broken.length}</b> broken</span>
          </div>
        </div>
        <div class="dashboard-grid reference-grid">
          <section>
            <h3>Uses <span>{rowRefs.outgoing.length}</span></h3>
            {#each rowRefs.outgoing as edge}
              <button class="dashboard-row reference-row" class:bad={edge.status !== 'ok'} on:click={() => inspectReferenceEdge(edge, 'outgoing')} disabled={!edgeTargetRef(edge)}>
                <code>{edgeLabel(edge)}</code>
                <span>{edge.raw_text}</span>
                <em>{edge.status}</em>
              </button>
            {:else}
              <div class="empty-row">This key does not reference another CSV key.</div>
            {/each}
          </section>
          <section>
            <h3>Used by <span>{rowRefs.incoming.length}</span></h3>
            {#each rowRefs.incoming as edge}
              <button class="dashboard-row reference-row" class:bad={edge.status !== 'ok'} on:click={() => inspectReferenceEdge(edge, 'incoming')}>
                <code>{edgeFromLabel(edge)}</code>
                <span>{edge.raw_text}</span>
                <em>{edge.status}</em>
              </button>
            {:else}
              <div class="empty-row">No keys reference this key.</div>
            {/each}
          </section>
        </div>
        <div class="reference-open-actions">
          <button on:click={() => openNavigationLocation(referenceFocus, true)} disabled={!referenceFocus}>Open selected string</button>
        </div>
        <details class="tool-advanced-block reference-recursive-details">
          <summary>Recursive paths <span>{rowRefs.transitive_outgoing.length + rowRefs.transitive_incoming.length}</span></summary>
          <p>Explore indirect connections across multiple strings.</p>
          <div class="dashboard-grid reference-grid">
            <section>
              <h3>Indirectly uses <span>{rowRefs.transitive_outgoing.length}</span></h3>
              {#each rowRefs.transitive_outgoing as edge}
                <button class="dashboard-row reference-row" class:bad={edge.status !== 'ok'} on:click={() => inspectReferenceEdge(edge, 'outgoing')} disabled={!edgeTargetRef(edge)}>
                  <code>{edgeLabel(edge)}</code>
                  <span>{edgeFromLabel(edge)}</span>
                  <em>{edge.status}</em>
                </button>
              {:else}
                <div class="empty-row">No indirect outgoing connections.</div>
              {/each}
            </section>
            <section>
              <h3>Indirectly used by <span>{rowRefs.transitive_incoming.length}</span></h3>
              {#each rowRefs.transitive_incoming as edge}
                <button class="dashboard-row reference-row" class:bad={edge.status !== 'ok'} on:click={() => inspectReferenceEdge(edge, 'incoming')}>
                  <code>{edgeFromLabel(edge)}</code>
                  <span>{edge.raw_text}</span>
                  <em>{edge.status}</em>
                </button>
              {:else}
                <div class="empty-row">No indirect incoming connections.</div>
              {/each}
            </section>
          </div>
        </details>
      {:else}
        <div class="empty-state">
          <strong>Choose a string to inspect</strong>
          <p>Search above or use the string currently selected in the editor.</p>
        </div>
      {/if}
    </section>
  {:else if tab === 'issues'}
    <section class="panel">
      <div class="panel-header">
        <div>
          <h1>Issues to resolve</h1>
          <p>Fix problems that can block a clean localization build. Unused keys are ignored.</p>
        </div>
        <div class="row-actions">
          <button on:click={() => previewIssueQuickFixSelection()} disabled={!selectedQuickFixableIssues.length}>Quick fix selected {selectedQuickFixableIssues.length || ''}</button>
          <button class="primary" on:click={validate} disabled={!workspace}>Validate</button>
        </div>
      </div>
      <div class="dashboard-cards">
        <div>
          <strong>{issueSummary.all}</strong>
          <span>Issues</span>
        </div>
        <div>
          <strong>{issueSummary.error}</strong>
          <span>Errors</span>
        </div>
        <div>
          <strong>{issueSummary.warning}</strong>
          <span>Warnings</span>
        </div>
        <div>
          <strong>{issueSummary.info}</strong>
          <span>Info</span>
        </div>
      </div>
      <div class="issue-toolbar">
        <input bind:this={issueSearchInput} aria-label="Search quality issues" placeholder="Search code, message, table, key, language, file" bind:value={issueSearch} />
        <select aria-label="Group quality issues" bind:value={issueGroupBy}>
          <option value="severity">Group by severity</option>
          <option value="code">Group by code</option>
          <option value="location">Group by file/table</option>
          <option value="language">Group by language</option>
        </select>
        <select aria-label="Sort quality issues" bind:value={issueSort}>
          <option value="severity">Sort severity</option>
          <option value="code">Sort code</option>
          <option value="table">Sort table</option>
          <option value="key">Sort key</option>
          <option value="language">Sort language</option>
        </select>
        <button on:click={() => setAllIssueGroups(false)}>Expand</button>
        <button on:click={() => setAllIssueGroups(true)}>Shrink</button>
      </div>
      <div class="issue-sections">
        {#each issueGroups as group}
          <section>
            <button class="issue-group-title" aria-expanded={!collapsedIssueGroups[group.key]} on:click={() => toggleIssueGroup(group.key)}>
              <span>
                <Icon name={collapsedIssueGroups[group.key] ? 'chevron-right' : 'chevron-down'} size={14} />
                {group.title}
              </span>
              <em>{group.items.length}</em>
            </button>
            {#if !collapsedIssueGroups[group.key]}
              {#each group.codeGroups as codeGroup}
                <div class="issue-code-group">
                  <div class="issue-code-title">
                    <strong>{codeGroup.title}</strong>
                    <span>{codeGroup.items.length}</span>
                    {#if groupQuickFixableIssues(codeGroup).length}
                      <button on:click={() => setIssueSelection(groupQuickFixableIssues(codeGroup), !allIssuesSelected(codeGroup.items))}>{allIssuesSelected(codeGroup.items) ? 'Deselect group' : 'Select group'}</button>
                      {#each groupIssuesByFixType(codeGroup.items) as fixGroup}
                        <button on:click={() => previewIssueQuickFixSelection(fixGroup.items)}>Fix {fixTypeLabel(fixGroup.type)} ({fixGroup.items.length})</button>
                      {/each}
                    {/if}
                  </div>
                  {#each codeGroup.items as issue}
                    <div class="issue-row {issue.severity}" class:navigable={issue.table && issue.key} class:disabled={!issue.table || !issue.key} role="button" tabindex={issue.table && issue.key ? 0 : -1} on:click={() => navigateToIssue(issue)} on:keydown={(event) => { if ((event.key === 'Enter' || event.key === ' ') && issue.table && issue.key) navigateToIssue(issue) }}>
                      <div class="issue-select">
                        <input type="checkbox" aria-label={`Select issue: ${issue.message}`} checked={!!selectedIssueIds[issueId(issue)]} disabled={!issueQuickFix(issue)} on:click|stopPropagation on:change={(event) => toggleIssueSelection(issue, event.currentTarget.checked)} />
                      </div>
                      <div>
                        <span>{issue.message}</span>
                        {#if issue.languageLabel}
                          <small>{issue.languageLabel}</small>
                        {/if}
                        {#if issueQuickFix(issue)}
                          <em>{fixTypeLabel(issueQuickFix(issue).type)}: {issueQuickFix(issue).from} -> {issueQuickFix(issue).to}</em>
                        {/if}
                      </div>
                      <div class="issue-side">
                        <code>{issue.table || issue.file || 'workspace'}{issue.key ? `#${issue.key}` : ''}</code>
                        {#if issueQuickFix(issue)}
                          <button on:click|stopPropagation={() => previewIssueQuickFixSelection([issue])}>Preview fix</button>
                        {/if}
                      </div>
                    </div>
                  {/each}
                </div>
              {/each}
            {/if}
          </section>
        {:else}
          <div class="empty-state">
            <strong>No issues found</strong>
            <p>{issueSearch ? 'Try another search.' : 'Run validation or keep shipping.'}</p>
          </div>
        {/each}
      </div>
    </section>
  {:else}
    <section class="panel settings-panel">
      <div class="panel-header">
        <div>
          <h1>Settings</h1>
          <p>Configure assistance, workspace conventions, and the interface.</p>
        </div>
        <div class="row-actions">
          <button on:click={loadAppSettings} disabled={!workspace}>Reload</button>
          <button class="primary" on:click={saveAppSettings} disabled={!workspace || !appSettingsDirty || workspaceWritesLocked}>Save settings</button>
        </div>
      </div>

      <div class="settings-layout">
        <aside class="settings-sidebar" aria-label="Settings sections">
          <span class="settings-group-label">AI assistance</span>
          <button class:active={settingsCategory === 'ai'} aria-current={settingsCategory === 'ai' ? 'page' : undefined} on:click={() => settingsCategory = 'ai'}>
            <strong>AI</strong>
            <small>Provider, sign-in, model</small>
          </button>
          <button class:active={settingsCategory === 'glossary'} aria-current={settingsCategory === 'glossary' ? 'page' : undefined} on:click={() => settingsCategory = 'glossary'}>
            <strong>Glossary</strong>
            <small>Canonical terms per language</small>
          </button>
          <button class:active={settingsCategory === 'context'} aria-current={settingsCategory === 'context' ? 'page' : undefined} on:click={() => settingsCategory = 'context'}>
            <strong>Game Context</strong>
            <small>Tone, lore, rules for AI</small>
          </button>
          <span class="settings-group-label">Workspace conventions</span>
          <button class:active={settingsCategory === 'aliases'} aria-current={settingsCategory === 'aliases' ? 'page' : undefined} on:click={() => settingsCategory = 'aliases'}>
            <strong>Aliases</strong>
            <small>Fast reference shortcuts</small>
          </button>
          <span class="settings-group-label">Interface</span>
          <button class:active={settingsCategory === 'appearance'} aria-current={settingsCategory === 'appearance' ? 'page' : undefined} on:click={() => settingsCategory = 'appearance'}>
            <strong>Appearance</strong>
            <small>Theme and local UI options</small>
          </button>
        </aside>

        <section class="settings-main">
          {#if settingsCategory === 'ai'}
            <div class="settings-section">
              <div>
                <h3>AI provider</h3>
                <p>Choose an API key or your ChatGPT subscription. Workspace choices are saved to <code>.lokate/ai/local_settings.json</code>, which is ignored by Git.</p>
              </div>
              <label>
                <span>Provider</span>
                <select value={appSettings.ai_provider} on:change={(event) => selectAiProvider(event.currentTarget.value)}>
                  <option value="openai_api">OpenAI API key</option>
                  <option value="chatgpt_subscription">ChatGPT subscription</option>
                </select>
              </label>

              {#if appSettings.ai_provider === 'chatgpt_subscription'}
                <div class="settings-note">
                  <strong>{chatgptAccount.signed_in ? 'ChatGPT connected' : chatgptLoginPending ? 'Waiting for sign-in' : 'ChatGPT not connected'}</strong>
                  <span>
                    {#if chatgptAccount.signed_in}
                      {chatgptAccount.email || 'Signed-in account'}{chatgptAccount.plan_type ? ` · ${chatgptAccount.plan_type}` : ''}
                    {:else}
                      Sign in in your browser to use the models available to your ChatGPT plan.
                    {/if}
                  </span>
                </div>
                {#if chatgptStatusError}
                  <div class="issue error">{chatgptStatusError}</div>
                {/if}
                <div class="settings-help-card">
                  <div>
                    <strong>ChatGPT subscription authentication</strong>
                    <span>Lokate runs an isolated Codex App Server session for sign-in, model discovery, and structured AI requests. It does not reuse or alter your normal Codex CLI login.</span>
                  </div>
                  <div class="row-actions">
                    <button on:click={refreshChatGptAccount} disabled={busy}>Refresh status</button>
                    {#if chatgptAccount.signed_in}
                      <button class="danger" on:click={signOutChatGpt} disabled={busy}>Sign out</button>
                    {:else}
                      <button class="primary" on:click={startChatGptLogin} disabled={busy || chatgptLoginPending}>
                        {chatgptLoginPending ? 'Waiting…' : 'Sign in with ChatGPT'}
                      </button>
                    {/if}
                  </div>
                </div>
                <label>
                  <span>Subscription model</span>
                  <div class="secret-row">
                    <select
                      value={appSettings.chatgpt_model}
                      disabled={!chatgptAccount.signed_in || aiModelsLoading}
                      on:change={(event) => updateAppSettings({ chatgpt_model: event.currentTarget.value })}
                    >
                      {#each aiModelOptions as option}
                        <option value={option.id}>{option.label}</option>
                      {/each}
                    </select>
                    <button on:click={refreshAiModels} disabled={!chatgptAccount.signed_in || aiModelsLoading}>
                      {aiModelsLoading ? 'Loading…' : 'Refresh models'}
                    </button>
                  </div>
                </label>
                <div class="settings-note">
                  <strong>Subscription scope</strong>
                  <span>All Lokate AI features use this provider after you save settings. Availability and limits follow the signed-in ChatGPT plan.</span>
                </div>
              {:else}
                <label>
                  <span>API key</span>
                  <div class="secret-row">
                    <input
                      type={showApiKey ? 'text' : 'password'}
                      value={appSettings.openai_api_key}
                      placeholder="sk-..."
                      autocomplete="off"
                      on:input={(event) => updateAppSettings({ openai_api_key: event.currentTarget.value })}
                    />
                    <button on:click={() => showApiKey = !showApiKey}>{showApiKey ? 'Hide' : 'Show'}</button>
                  </div>
                </label>
                <label>
                  <span>Model</span>
                  <select value={appSettings.openai_model} on:change={(event) => updateAppSettings({ openai_model: event.currentTarget.value })}>
                    {#each aiModelOptions as option}
                      <option value={option.id}>{option.label}</option>
                    {/each}
                  </select>
                </label>
                <label>
                  <span>Base URL</span>
                  <input
                    value={appSettings.openai_base_url}
                    placeholder="https://api.openai.com/v1"
                    on:input={(event) => updateAppSettings({ openai_base_url: event.currentTarget.value })}
                  />
                </label>
                <div class="settings-note">
                  <strong>{appSettings.openai_api_key ? 'API key configured' : 'API key missing'}</strong>
                  <span>AI generation also falls back to <code>OPENAI_API_KEY</code> when this field is empty.</span>
                </div>
                <div class="settings-help-card">
                  <div>
                    <strong>Need an OpenAI API key?</strong>
                    <span>Create a project key, paste it here, then save settings. Keep it private; this local settings file is ignored by Git.</span>
                    <code>{openAiApiKeysUrl}</code>
                  </div>
                  <button class="button-link primary" on:click={openOpenAiApiKeys}>Get API key</button>
                </div>
              {/if}

              <div class="settings-note">
                <strong>API token usage log</strong>
                <span>Recent metered API usage from this session. ChatGPT subscription requests do not expose API billing token data here.</span>
              </div>
              <div class="token-usage-log">
                {#each tokenUsageLog as entry}
                  <div>
                    <strong>{entry.label}</strong>
                    <span>{entry.model} · {entry.at}</span>
                    <code>{tokenUsageSummary(entry.usage)}</code>
                  </div>
                {:else}
                  <div class="empty-state compact">
                    <strong>No AI token usage yet</strong>
                    <p>Generate a draft, glossary, or game context to see request cost.</p>
                  </div>
                {/each}
              </div>
            </div>
          {:else if settingsCategory === 'glossary'}
            <div class="settings-section glossary-settings-section">
              <div class="settings-section-head">
                <div>
                  <h3>Glossary</h3>
                  <p>Saved to <code>.lokate/ai/glossary.json</code> and sent to AI for consistent terminology.</p>
                </div>
                <div class="row-actions">
                  <button on:click={addGlossaryTerm} disabled={!workspace}>Add term</button>
                  <button on:click={aiCreateGlossary} disabled={!workspace || busy}>AI create</button>
                  <button on:click={() => aiTranslateGlossary()} disabled={!workspace || busy || !(glossaryState.terms || []).length}>AI translate all</button>
                  <button on:click={() => aiTranslateGlossary(selectedGlossaryTermIndexes)} disabled={!workspace || busy || !selectedGlossaryTermCount}>AI translate selected {selectedGlossaryTermCount}</button>
                  <button on:click={clearGlossaryTermSelection} disabled={!selectedGlossaryTermCount}>Clear selection</button>
                  <button class="primary" on:click={saveGlossary} disabled={!workspace || !glossaryDirty || workspaceWritesLocked}>Save glossary</button>
                </div>
              </div>
              <div class="glossary-list">
                {#each glossaryState.terms || [] as term, index}
                  <article class:selected={selectedGlossaryTermIds[index]} class="glossary-card">
                    <div class="glossary-main-fields">
                      <label class="check-row compact-check glossary-select-row">
                        <input type="checkbox" checked={!!selectedGlossaryTermIds[index]} on:change={(event) => setGlossaryTermSelected(index, event.currentTarget.checked)} />
                        <span>AI translate</span>
                      </label>
                      <label>
                        <span>Source term</span>
                        <input value={term.source} on:input={(event) => updateGlossaryTerm(index, { source: event.currentTarget.value })} />
                      </label>
                      <label>
                        <span>Meaning</span>
                        <input value={term.meaning} on:input={(event) => updateGlossaryTerm(index, { meaning: event.currentTarget.value })} />
                      </label>
                      <label class="check-row compact-check">
                        <input type="checkbox" checked={term.locked} on:change={(event) => updateGlossaryTerm(index, { locked: event.currentTarget.checked })} />
                        <span>Locked</span>
                      </label>
                    </div>
                    <label>
                      <span>Notes</span>
                      <textarea value={term.notes} on:input={(event) => updateGlossaryTerm(index, { notes: event.currentTarget.value })}></textarea>
                    </label>
                    <div class="glossary-translations">
                      {#each (state?.languages || []) as language}
                        {#if language !== sourceLanguage}
                          <label>
                            <span>{languageShortName(language)}</span>
                            <input value={term.translations?.[language] || ''} on:input={(event) => updateGlossaryTranslation(index, language, event.currentTarget.value)} />
                          </label>
                        {/if}
                      {/each}
                    </div>
                    <div class="style-card-actions">
                      <code>{term.locked ? 'locked: error when missing' : 'warning when missing'}</code>
                      <button class="danger" on:click={() => deleteGlossaryTerm(index)}>Delete</button>
                    </div>
                  </article>
                {:else}
                  <div class="empty-state">
                    <strong>No glossary terms</strong>
                    <p>Add important nouns, verbs, UI terms, and game-specific names.</p>
                  </div>
                {/each}
              </div>
            </div>
          {:else if settingsCategory === 'context'}
            <div class="settings-section">
              <div class="settings-section-head">
                <div>
                  <h3>Game Context</h3>
                  <p>Saved to <code>.lokate/ai/game_context.md</code> and included in every AI translation request.</p>
                </div>
                <div class="row-actions">
                  <button on:click={aiGenerateGameContext} disabled={!workspace || busy}>AI generate</button>
                  <button class="primary" on:click={saveGameContext} disabled={!workspace || !gameContextDirty || workspaceWritesLocked}>Save context</button>
                </div>
              </div>
              <textarea class="game-context-editor" aria-label="Game context" value={gameContextText} on:input={(event) => updateGameContext(event.currentTarget.value)} spellcheck="false"></textarea>
            </div>
          {:else if settingsCategory === 'aliases'}
            <div class="settings-section alias-settings-section">
              <div class="settings-section-head">
                <div>
                  <h3>Reference Aliases</h3>
                  <p>Type <code>@shortcut</code> in source or arg fields, then press <code>Space</code> to expand it.</p>
                </div>
                <div class="row-actions">
                  <button on:click={addReferenceAlias} disabled={!workspace}>New alias</button>
                  <button class="primary" on:click={saveReferenceAliases} disabled={!workspace || !referenceAliasDirty || workspaceWritesLocked}>Save aliases</button>
                </div>
              </div>
              <div class="asset-toolbar">
                <input aria-label="Search reference aliases" placeholder="Search aliases" bind:value={aliasSearch} />
                <span>{filteredReferenceAliases.length} alias{filteredReferenceAliases.length === 1 ? '' : 'es'}</span>
              </div>
              <div class="alias-list">
                {#each filteredReferenceAliases as alias (alias.index)}
                  <article class="alias-card">
                    <label>
                      <span>Shortcut</span>
                      <div class="alias-shortcut-input">
                        <b>@</b>
                        <input value={alias.shortcut} on:input={(event) => updateReferenceAlias(alias.index, { shortcut: event.currentTarget.value })} placeholder="coin" />
                      </div>
                    </label>
                    <label>
                      <span>Expands to</span>
                      <div
                        class="combo alias-expand-combo"
                        data-input-layer={aliasExpandOpen && aliasExpandEditingIndex === alias.index ? 'aliasExpand' : 'app'}
                        role="presentation"
                        on:keydown={(event) => handleAliasExpandKeydown(event, alias.index)}
                        on:focusout={(event) => handleAliasExpandFocusout(event, alias.index)}
                        on:click|stopPropagation
                      >
                        <input
                          value={alias.value}
                          on:focus={() => openAliasExpandPicker(alias.index)}
                          on:input={(event) => { updateReferenceAlias(alias.index, { value: event.currentTarget.value }); openAliasExpandPicker(alias.index) }}
                          placeholder="[table#key], [json.file.path], <sprite name=...>"
                        />
                        {#if aliasExpandOpen && aliasExpandEditingIndex === alias.index}
                          <div class="combo-menu" role="listbox" aria-label="Alias expansion targets">
                            {#each aliasExpandOptions as item, optionIndex}
                              <button role="option" aria-selected={optionIndex === aliasExpandIndex} class:active={optionIndex === aliasExpandIndex} on:pointermove={() => (aliasExpandIndex = optionIndex)} on:click={() => chooseAliasExpandOption(alias.index, item)}>
                                <strong>{item.label}</strong>
                                <span>{comboPreviewValue(item)}</span>
                              </button>
                            {:else}
                              <div class="combo-empty">{aliasExpandLoading ? 'Loading references...' : 'No references found'}</div>
                            {/each}
                          </div>
                        {/if}
                      </div>
                    </label>
                    <label>
                      <span>Note</span>
                      <input value={alias.note} on:input={(event) => updateReferenceAlias(alias.index, { note: event.currentTarget.value })} placeholder="Optional hint" />
                    </label>
                    <div class="style-card-actions">
                      <code>@{alias.shortcut} -> {alias.value || '-'}</code>
                      <button class="danger" on:click={() => deleteReferenceAlias(alias.index)}>Delete</button>
                    </div>
                  </article>
                {:else}
                  <div class="empty-state">
                    <strong>No aliases yet</strong>
                    <p>Create one from the current selected key, then type it in an editable source field.</p>
                  </div>
                {/each}
              </div>
            </div>
          {:else if settingsCategory === 'appearance'}
            <div class="settings-section">
              <div>
                <h3>Appearance</h3>
                <p>Theme is stored in this browser profile for the desktop UI.</p>
              </div>
              <label>
                <span>Theme</span>
                <select bind:value={theme}>
                  {#each themeOptions as option}
                    <option value={option.id}>{option.label}</option>
                  {/each}
                </select>
              </label>
              <div class="settings-note">
                <strong>{themeOptions.find((item) => item.id === theme)?.label || theme}</strong>
                <span>Changing the theme applies immediately.</span>
              </div>
            </div>
          {/if}
        </section>
      </div>
    </section>
  {/if}
  </div>

  {#if editorContextOpen && selectedRow && (tab === 'editor' || tab === 'formats')}
    <div class="modal-backdrop editor-context-backdrop" data-input-layer="editorContext" role="presentation" on:wheel|preventDefault|stopPropagation on:pointerdown|stopPropagation on:click|stopPropagation>
      <div bind:this={editorContextDialog} class="create-modal editor-context-modal" role="dialog" aria-modal="true" aria-labelledby="editor-context-title" aria-describedby="editor-context-description" tabindex="-1" on:wheel|stopPropagation on:pointerdown|stopPropagation>
        <div class="modal-header">
          <div>
            <h2 id="editor-context-title">{isFormatTable ? 'Format Context' : 'Translation Context'}</h2>
            <p id="editor-context-description">{selectedTable}#{selectedRow.key}{isFormatTable ? ' · format' : ''}</p>
          </div>
          <button on:click={closeEditorContext}>Close</button>
        </div>
        <div class="create-panel editor-context-content">
          {#if rowStyleUsages.length}
            <section class="editor-context-section">
              <div class="editor-context-section-heading">
                <div>
                  <strong>Styles used</strong>
                  <small>Formatting applied by the selected string.</small>
                </div>
              </div>
              <div class="style-reference-list">
                {#each rowStyleUsages as item}
                  <button class="style-reference-pill" on:click={() => openStyleReference({ type: 'style', name: item.name })}>
                    <span>{item.name}</span>
                    <small>{item.tag}</small>
                  </button>
                {/each}
              </div>
            </section>
          {/if}

          {#if preview?.diagnostics?.length}
            <section class="editor-context-section">
              <div class="editor-context-section-heading">
                <div>
                  <strong>Validation</strong>
                  <small>{preview.diagnostics.length} issue{preview.diagnostics.length === 1 ? '' : 's'} found in this value.</small>
                </div>
              </div>
              {#each preview.diagnostics as issue}
                <div class="issue error">{issue.message}</div>
              {/each}
            </section>
          {/if}

          {#if !isFormatTable}
            <section class="editor-context-section ai-draft-section">
              <div class="editor-context-section-heading ai-draft-section-heading">
                <div>
                  <strong>AI draft</strong>
                  <small>Generate and review suggestions for every target language.</small>
                </div>
                <div class="ai-draft-toolbar">
                  <label class="ai-model-field">
                    <span>Model</span>
                    <select class="compact-input" bind:value={aiModel} title="Optional model override">
                      {#each aiModelOptions as option}
                        <option value={option.id}>{option.label}</option>
                      {/each}
                    </select>
                  </label>
                  <button on:click={showAiContext}>Preview context</button>
                  <button class="primary" on:click={generateAiDraft} disabled={!canEditText || busy}>Generate all languages</button>
                </div>
              </div>
              {#if pendingCurrentDrafts.length}
                <div class="ai-draft-list">
                  {#each pendingCurrentDrafts as draft}
                    <div class="ai-draft">
                      <div class="ai-draft-heading">
                        <strong>{draft.language}</strong>
                        <small>{draft.model} · {draft.created_at}</small>
                      </div>
                      <div class="ai-draft-compare">
                        <div class="ai-draft-current">
                          <span>Current translation</span>
                          <pre>{draft.context?.current_target || '-'}</pre>
                        </div>
                        <div class="ai-draft-suggestion">
                          <span>Proposed draft</span>
                          <pre>{draft.suggestion.translated_text}</pre>
                        </div>
                      </div>
                      {#if draft.diagnostics?.length}
                        {#each draft.diagnostics as issue}
                          <div class="issue {issue.severity}">{issue.message}</div>
                        {/each}
                      {/if}
                      <div class="ai-draft-meta">
                        <span>{draftConfidenceLabel(draft)}</span>
                        <span>{draftTokenLabel(draft)}</span>
                      </div>
                      {#if draft.suggestion.notes}<small>{draft.suggestion.notes}</small>{/if}
                      <div class="row-actions ai-draft-actions">
                        <button class="primary" on:click={() => acceptAiDraft(draft)} disabled={workspaceWritesLocked || draft.diagnostics?.some((issue) => issue.severity === 'error')}>Accept</button>
                        <button class="danger" on:click={() => rejectAiDraft(draft)} disabled={workspaceWritesLocked}>Discard</button>
                      </div>
                    </div>
                  {/each}
                </div>
              {:else}
                <div class="disabled-section">No pending AI drafts for this key.</div>
              {/if}
              {#if aiContextPreview}
                <details class="ai-context-preview">
                  <summary>Context sent to AI</summary>
                  <pre>{aiContextPreview}</pre>
                </details>
              {/if}
            </section>
          {/if}

          <details class="inspector-details editor-context-workflow">
            <summary>
              <span>Workflow details</span>
              <small>{status}</small>
            </summary>
            <div class="inspector-details-body">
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
              <button on:click={saveWorkflow} disabled={workspaceWritesLocked}>Save status and notes</button>
            </div>
          </details>
        </div>
      </div>
    </div>
  {/if}

  {#if quickFixModalOpen}
    <div class="modal-backdrop nested-backdrop" data-input-layer="quickFix" role="presentation" on:wheel|preventDefault|stopPropagation on:pointerdown|stopPropagation on:click|stopPropagation>
      <div class="nested-modal quick-fix-modal" role="dialog" aria-modal="true" aria-labelledby="quick-fix-title" aria-describedby="quick-fix-description" tabindex="-1" on:wheel|stopPropagation on:pointerdown|stopPropagation>
        <div class="modal-header">
          <div>
            <h2 id="quick-fix-title">Apply Quick Fixes</h2>
            <p id="quick-fix-description">{pendingQuickFixChanges.length} change{pendingQuickFixChanges.length === 1 ? '' : 's'} will be applied. Backups are created normally.</p>
          </div>
          <button on:click={closeQuickFixModal}>Close</button>
        </div>
        <div class="create-panel">
          <div class="quick-fix-list">
            {#each pendingQuickFixChanges as change}
              <article class="quick-fix-card">
                <div>
                  <strong>{change.table}#{change.key}</strong>
                  <span>{change.language || 'format'}</span>
                </div>
                <span class="quick-fix-type">{fixTypeLabel(change.fixType)}</span>
                <code>{change.from} -> {change.to}</code>
                <div class="quick-fix-diff">
                  <span>{change.before}</span>
                  <span>{change.after}</span>
                </div>
              </article>
            {/each}
          </div>
        </div>
        <div class="modal-actions">
          <button class="primary" on:click={applyPendingQuickFixes}>Apply fixes</button>
          <button on:click={closeQuickFixModal}>Cancel</button>
        </div>
      </div>
    </div>
  {/if}

  {#if publishModalOpen}
    <div class="modal-backdrop nested-backdrop" data-input-layer="publish" role="presentation" on:wheel|preventDefault|stopPropagation on:pointerdown|stopPropagation on:click|stopPropagation>
      <div class="nested-modal publish-modal" role="dialog" aria-modal="true" aria-labelledby="publish-title" aria-describedby="publish-description" tabindex="-1" on:wheel|stopPropagation on:pointerdown|stopPropagation>
        <div class="modal-header">
          <div>
            <h2 id="publish-title">Publish Localization Version</h2>
            <p id="publish-description">Create a semver release snapshot for translator-facing diffs.</p>
          </div>
          <button on:click={() => publishModalOpen = false}>Close</button>
        </div>
        <div class="create-panel publish-form">
          <label>
            <span>Version</span>
            <input bind:value={releaseVersion} placeholder="1.0.0" />
          </label>
          <label>
            <span>Release note</span>
            <textarea bind:value={releaseNote} placeholder="What changed for translators?"></textarea>
          </label>
          <label class="checkbox-line">
            <input type="checkbox" bind:checked={updateScanAfterPublish} />
            <span>Update scanned baseline after publishing</span>
          </label>
          <div class="change-summary compact-summary">
            <div><strong>{staleState?.stale?.length || 0}</strong><span>Stale cells</span></div>
            <div><strong>{staleState?.missing?.length || 0}</strong><span>Missing cells</span></div>
            <div><strong>{releaseDiffResult?.cells_changed || 0}</strong><span>Changed cells vs selected</span></div>
          </div>
        </div>
        <div class="modal-actions">
          <button class="primary" on:click={createReleaseFromUi} disabled={!releaseVersion.trim() || workspaceWritesLocked}>Publish</button>
          <button on:click={() => publishModalOpen = false}>Cancel</button>
        </div>
      </div>
    </div>
  {/if}

  {#if creatingKey}
    <div class="modal-backdrop" data-input-layer="composer" role="presentation" on:keydown={() => {}} on:wheel|preventDefault|stopPropagation on:pointerdown|stopPropagation={() => closeFloatingPanels()} on:click|stopPropagation>
      <div class="create-modal" role="dialog" aria-modal="true" aria-labelledby="composer-title" aria-describedby="composer-description" tabindex="-1" on:keydown={() => {}} on:wheel|stopPropagation on:pointerdown|stopPropagation on:click={() => closeFloatingPanels()}>
        <div class="modal-header">
          <div>
            <h2 id="composer-title">{composerMode === 'create' ? 'Create Key' : composerMode === 'row' ? 'Edit Value' : 'Edit Arg'}</h2>
            <p id="composer-description">{composerMode === 'arg' ? composerArg : selectedTable}</p>
          </div>
          <button on:click={closeComposer}>Close</button>
        </div>
        <div class="create-panel">
          {#if composerMode === 'create'}
            <div class="row-fields create-identity-fields">
              <label>
                <span>Table</span>
                <div class="combo create-table-picker" data-input-layer={createTablePickerOpen ? 'createTablePicker' : 'composer'} role="presentation" on:keydown={handleCreateTableKeydown} on:click|stopPropagation>
                  <input
                    value={createTableQuery}
                    placeholder="Filter tables"
                    on:focus={() => { createTablePickerOpen = true; createTableIndex = 0 }}
                    on:input={handleCreateTableInput}
                  />
                  {#if createTablePickerOpen}
                    <div class="combo-menu" role="listbox" aria-label="Create key table">
                      {#each createTableOptions as table, index (table.key)}
                        <button role="option" aria-selected={index === createTableIndex} class:active={index === createTableIndex} type="button" on:click={() => setCreateTargetTable(table.key)}>
                          <strong>{table.key}</strong>
                          <span>{table.is_format ? 'Format table' : 'Translator table'}{table.path ? ` · ${table.path}` : ''}</span>
                        </button>
                      {:else}
                        <div class="combo-empty">No matching tables.</div>
                      {/each}
                    </div>
                  {/if}
                </div>
              </label>
              <label>
                <span>Key</span>
                <input bind:value={newKey} placeholder="new_key" />
              </label>
            </div>
          {:else if !isFormatTable && composerMode === 'row'}
            <div class="row-fields compact-identity-fields">
              <label>
                <span>Key</span>
                <input bind:value={draftKey} />
              </label>
            </div>
          {/if}

          <div class="composer-render-sticky">
            <div class="field-label inline label-row">
              <span>Rendered</span>
              <label class="language-select render-language-select">
                <span>Preview language</span>
                <select aria-label="Preview language" value={activeComposerRenderLanguage} on:change={(event) => setComposerRenderLanguage(event.currentTarget.value)}>
                  {#each renderLanguages as language}
                    <option value={language}>{language}</option>
                  {/each}
                </select>
              </label>
            </div>
            <div class="rendered rich-text composer-rendered" style={renderedBoxStyle(composerRenderedText)}>
              {#each newPreviewParts as part}
                {#if part.kind === 'sprite'}
                  <span class={`rich-sprite ${part.classes}`} style={part.style} title={part.name} role="button" tabindex="0" on:dblclick={() => openSpriteReference(part.name)} on:keydown={(event) => handleSpriteReferenceKeydown(event, part.name)}>{part.sprite ? '' : `:${part.name}:`}</span>
                {:else}
                  <span class={part.classes} style={part.style}>{part.text}</span>
                {/if}
              {/each}
            </div>
          </div>

          {#if isFormatTable}
            <label class="check-row">
              <input type="checkbox" checked={useManualOverride} on:change={(event) => setTextMode(event.currentTarget.checked)} />
              <span>Text mode</span>
            </label>
            {#if !useManualOverride && formatGroups.length}
              <div class="format-groups-heading">
                <div>
                  <span>Source groups</span>
                  <small>Each source keeps its own arguments.</small>
                </div>
                <button type="button" on:click={addFormatGroup}>Add group</button>
              </div>
              <div class="format-groups">
                {#each formatGroups as group, groupIndex (group.id)}
                  <section class="format-group">
                    <div class="format-group-header">
                      <strong>Group {groupIndex + 1}</strong>
                      <button type="button" on:click={() => removeFormatGroup(group.id)}>Remove</button>
                    </div>
                    <label>
                      <span>Source</span>
                      <div class="combo" data-input-layer={sourceRefOpen && activeFormatGroupId === group.id ? 'sourceRef' : 'composer'} role="presentation" on:keydown={handleSourceRefKeydown} on:click|stopPropagation>
                        <input
                          value={group.sourceRef}
                          on:focus={() => { activeFormatGroupId = group.id; sourceRefOpen = true; sourceRefIndex = 0; void ensureCompletionItems() }}
                          on:input={(event) => { activeFormatGroupId = group.id; sourceRefOpen = true; sourceRefIndex = 0; void ensureCompletionItems(); updateFormatGroupSource(group.id, event.currentTarget.value) }}
                          on:keydown={(event) => handleReferenceAliasKeydown(event, async (value) => updateFormatGroupSource(group.id, normalizeSourceRef(value)))}
                          placeholder="table#key or @alias"
                        />
                        {#if sourceRefOpen && activeFormatGroupId === group.id}
                          <div class="combo-menu" role="listbox" aria-label="Source references">
                            {#each sourceRefOptions as item, index}
                              <button role="option" aria-selected={index === sourceRefIndex} class:active={index === sourceRefIndex} on:pointermove={() => (sourceRefIndex = index)} on:click={() => chooseFormatGroupSource(item)}>
                                <strong>{item.label}</strong>
                                <span>{comboPreviewValue(item)}</span>
                              </button>
                            {:else}
                              <div class="combo-empty">No format source refs</div>
                            {/each}
                          </div>
                        {/if}
                      </div>
                    </label>
                    <div class="source rich-text">
                      {#each productionTextParts(group.sourceValue || 'Choose a format source.') as part}
                        {#if part.kind === 'sprite'}
                          <span class={`rich-sprite ${part.classes}`} style={part.style} title={part.name} role="button" tabindex="0" on:dblclick={() => openSpriteReference(part.name)} on:keydown={(event) => handleSpriteReferenceKeydown(event, part.name)}>{part.sprite ? '' : `:${part.name}:`}</span>
                        {:else}
                          <span class={part.classes} style={part.style}>{part.text}</span>
                        {/if}
                      {/each}
                    </div>
                    {#if group.argNames.length}
                      <div class="field-label inline">Args</div>
                      <div class="arg-builder">
                        {#each group.argNames as arg}
                          {@const renderedArg = formatGroupArgPreview(formatGroupArgPreviews, group.id, arg, group.argValues[arg])}
                          <div class="arg-row">
                            <span>{arg}</span>
                            <input
                              data-json-autocomplete
                              value={group.argValues[arg] || ''}
                              aria-label={`Argument ${arg}`}
                              aria-autocomplete="list"
                              aria-controls="json-autocomplete-options"
                              on:focus={prepareJsonCompletion}
                              on:input={(event) => { updateFormatGroupArg(group.id, arg, event.currentTarget.value); handleJsonCompletionInput(event) }}
                              on:keydown={(event) => handleReferenceAliasKeydown(event, async (value) => updateFormatGroupArg(group.id, arg, value))}
                              placeholder="Sample, raw arg, or @alias"
                            />
                            <output
                              class="arg-rendered"
                              aria-label={`Rendered ${arg}`}
                              aria-live="polite"
                              title={renderedArg.value || renderedArg.text}
                            >{renderedArg.text}</output>
                          </div>
                        {/each}
                      </div>
                    {:else}
                      <div class="format-group-empty">This source has no arguments.</div>
                    {/if}
                  </section>
                {/each}
              </div>
            {:else if !useManualOverride}
              <div class="format-groups-heading">
                <span>No source groups detected.</span>
                <button type="button" on:click={addFormatGroup}>Add group</button>
              </div>
            {/if}
            {#if useManualOverride || (!formatGroups.length && !!newValue)}
              <label>
                <span>Text</span>
                <textarea
                  data-json-autocomplete={composerMode === 'row' ? '' : undefined}
                  bind:value={newValue}
                  aria-label={composerMode === 'row' ? 'Format value' : 'Source text'}
                  aria-autocomplete={composerMode === 'row' ? 'list' : undefined}
                  aria-controls={composerMode === 'row' ? 'json-autocomplete-options' : undefined}
                  aria-activedescendant={composerMode === 'row' && jsonCompletion && activeJsonCompletionOptions.length ? `json-autocomplete-option-${jsonCompletionIndex}` : undefined}
                  on:focus={prepareJsonCompletion}
                  on:input={handleJsonCompletionInput}
                  on:keydown={(event) => handleReferenceAliasKeydown(event, async (value) => { newValue = value })}
                  placeholder="Type the raw source string here. Use @alias then Space to expand."
                ></textarea>
              </label>
            {/if}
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
            <textarea
              data-json-autocomplete={composerMode === 'row' ? '' : undefined}
              bind:value={newValue}
              aria-label={composerMode === 'row' ? `Value for ${activeComposerRenderLanguage}` : 'Source value'}
              aria-autocomplete={composerMode === 'row' ? 'list' : undefined}
              aria-controls={composerMode === 'row' ? 'json-autocomplete-options' : undefined}
              aria-activedescendant={composerMode === 'row' && jsonCompletion && activeJsonCompletionOptions.length ? `json-autocomplete-option-${jsonCompletionIndex}` : undefined}
              on:focus={prepareJsonCompletion}
              on:input={handleJsonCompletionInput}
              on:keydown={(event) => handleReferenceAliasKeydown(event, async (value) => { newValue = value })}
              placeholder={composerMode === 'row' ? `Type the value for ${activeComposerRenderLanguage}.` : 'Type the source string for this key. Use @alias then Space to expand.'}
            ></textarea>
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
          <button class="primary" on:click={createKey} disabled={workspaceWritesLocked}>{composerMode === 'create' ? 'Create key' : composerMode === 'row' && !isFormatTable ? `Save ${languageShortName(activeComposerRenderLanguage)}` : 'Save'}</button>
          <button on:click={closeComposer}>Cancel</button>
        </div>
      </div>
    </div>
  {/if}

  {#if contextMenu}
    <div
      class="context-menu"
      data-input-layer="contextMenu"
      style={`left: ${contextMenu.x}px; top: ${contextMenu.y}px; --context-menu-width: ${contextMenuWidth}px`}
      role="menu"
      aria-label={contextMenu.type === 'row' ? 'String actions' : 'Table actions'}
      tabindex="-1"
      on:click|stopPropagation
      on:pointerdown|stopPropagation
      on:keydown={handleContextMenuKeydown}
      on:contextmenu|preventDefault|stopPropagation
    >
      {#if contextMenu.type === 'row'}
        <button role="menuitem" on:click={() => selectRowFromMenu()}>Open key</button>
        <button role="menuitem" on:click={() => editRowFromMenu()}>Edit key</button>
        <button role="menuitem" on:click={() => duplicateRowFromMenu()} disabled={!canEditStructure}>Duplicate key</button>
        <div class="context-menu-separator"></div>
        <button role="menuitem" on:click={() => inspectRowReferencesFromMenu()}>Inspect references</button>
        <button role="menuitem" on:click={() => copyTextFromMenu(`[${contextMenu.table || selectedTable}#${contextMenu.row.key}]`, `Copied [${contextMenu.table || selectedTable}#${contextMenu.row.key}]`)}>Copy reference</button>
        <button role="menuitem" on:click={() => createAliasFromMenu()}>Create alias</button>
        <div class="context-menu-separator"></div>
        <button role="menuitem" class="danger-action" on:click={() => deleteRowFromMenu()} disabled={!canEditStructure}>Delete key</button>
      {:else if contextMenu.type === 'table'}
        <button role="menuitem" on:click={() => selectTableFromMenu()}>Open table</button>
        <button role="menuitem" on:click={() => createKeyInTableFromMenu()} disabled={!workspace || !(canEditStructure || contextMenu.table?.is_translator)}>New key in table</button>
        <button role="menuitem" on:click={() => copyTextFromMenu(contextMenu.table?.key, `Copied ${contextMenu.table?.key}`)}>Copy table key</button>
        <div class="context-menu-separator"></div>
        <button role="menuitem" on:click={() => openTableSourceFromMenu()} disabled={!contextMenu.table?.path}>Open source in file explorer</button>
        <button role="menuitem" on:click={() => { closeContextMenu(); validate() }} disabled={!workspace}>Validate workspace</button>
        <button role="menuitem" on:click={() => { closeContextMenu(); generate(false) }} disabled={!workspace || role !== 'developer' || workspaceWritesLocked}>Generate outputs</button>
      {/if}
    </div>
  {/if}

  <footer role="status" aria-live="polite" aria-atomic="true">{log}</footer>
</main>
