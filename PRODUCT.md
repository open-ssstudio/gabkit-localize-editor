# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Lokate serves localization engineers who own developer-controlled localization workspaces and translators or reviewers who edit, validate, and approve localized content. They work across dense tables, source references, structured text, validation issues, and release preparation rather than isolated prose documents.

## Product Purpose

Lokate turns an existing CSV- and JSON-based game localization workspace into a reliable desktop workflow for opening projects, editing translations, understanding source context, validating quality, reviewing changes, exchanging translator packages, generating AI-assisted drafts, and publishing versioned outputs. Success means users can move from source change to reviewed release without losing the canonical developer-owned files or obscuring how a localized value was produced.

## Positioning

Lokate keeps the project's existing localization files canonical while adding reference-aware editing, validation, workflow metadata, AI assistance, history, and release tooling around them. It augments the repository-owned workflow instead of replacing it with a hosted translation database.

## Operating Context

The application is a Tauri desktop workspace built with Svelte. Users navigate between overview, string editing, review, quality, references, structured JSON and sprite data, workspace tools, settings, and publish flows. Work frequently involves dense tabular comparison, keyboard navigation, inline localization syntax, source and target languages, stale-state review, and local files under version control.

## Capabilities and Constraints

- CSV and JSON workspace files remain the canonical localization source.
- SQLite stores local workflow metadata, while tracked history, release, glossary, and AI context data live under `.lokate/`.
- Existing Tauri commands, persistence behavior, validation rules, keyboard shortcuts, content, and workspace compatibility must remain functional through visual redesigns.
- AI requests remain anonymous and must not expose internal table names, keys, file paths, or IDs unless that product decision changes explicitly.
- The interface must support dense desktop work and compact windows without hiding essential actions or state.
- No customer claims, performance benchmarks, testimonials, or commercial facts are available and must not be invented.

## Brand Commitments

- Product name: Lokate.
- The product should feel like a serious working instrument for localization rather than a generic project dashboard.
- The current visual language and any prior UI/UX-guide styling are not binding; the replacement may establish a new visual world while preserving the product's functionality and terminology.
- The replacement visual system should sit at the craft level of Linear and PlanetScale: Linear's calm, low-noise application precision combined with PlanetScale's explicit grid, monospaced operational language, and direct high-contrast signals. The earlier Patch Ledger and Transit Network directions are explicitly superseded.

## Evidence on Hand

- Product scope and supported workflows: `README.md` and `docs/LOKATE_USAGE_GUIDE.md`.
- Architecture and implementation constraints: `system_design.md`, `CODEX_HANDOFF.md`, and the Rust/Svelte source tree.
- Representative workspace data: `example/`.
- No approved photography, illustration library, customer evidence, or external brand system is present.

## Product Principles

- Keep repository-owned localization data understandable and recoverable.
- Make dense multilingual state easy to scan before making it decorative.
- Reveal context, validation, and provenance at the point of decision.
- Preserve keyboard speed and predictable desktop-tool behavior.
- Keep automated assistance reviewable before it reaches canonical files.

## Accessibility & Inclusion

The desktop interface must meet WCAG expectations for keyboard access, visible focus, semantic state, contrast, reduced motion, forced colors, and compact-window operation. Localization content and controls must remain usable with long labels, varied scripts, and translated strings.
