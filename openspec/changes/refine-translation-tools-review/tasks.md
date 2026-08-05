## 1. Navigation And Shared Toolbar

- [x] 1.1 Move Translation to the first position inside Tools and update related user-facing navigation labels.
- [x] 1.2 Remove the Formats-only header and give Translation and Formats one table/count/search-first toolbar structure and responsive layout.
- [x] 1.3 Remove the language selector from Formats and collapse its responsive toolbar without changing Translation.

## 2. Composer Refinement

- [x] 2.1 Hide the optional Id input, place Key in the compact identity-field position, and preserve existing create/update payload compatibility.
- [x] 2.2 Tighten Rendered label-to-preview spacing without changing other editor section spacing.

## 3. Review Long-Text Usability

- [x] 3.1 Make compact Review preview text selectable without triggering cell workflow selection.
- [x] 3.2 Add a keyboard-dismissible full-text Review dialog with complete comparison values and copy-all support.

## 4. Verification And Handoff

- [x] 4.1 Run the frontend production build and focused source/mechanical checks for navigation labels, toolbar order, modal input layering, and long-text selection.
- [x] 4.2 Run `openspec validate refine-translation-tools-review --strict`, record user-visible behavior in the change artifacts, and write the implementation handoff; no sample-workspace data update is required because the change is presentation-only.
