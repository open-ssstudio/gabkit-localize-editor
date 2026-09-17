## Context

Sprite discovery currently calls `read_dir` once for the workspace `sprites/`
directory in both the shared core catalog and the desktop cache dependency
collector. The metadata parsers already derive image paths relative to each
metadata file, so their behavior is compatible with nested layouts; only file
enumeration is flat. Because the catalog and cache collector enumerate files
separately, changing just one would either leave nested sprites undiscoverable
or allow stale cached results.

## Goals / Non-Goals

**Goals:**

- Discover supported Unity and TexturePacker metadata at arbitrary depth under
  `sprites/`.
- Keep catalog loading and cache fingerprint inputs on one shared discovery
  contract.
- Preserve deterministic ordering, relative paths, parsing behavior, and merge
  precedence.

**Non-Goals:**

- Following symlinked files, directory symlinks, or Windows junctions.
- Scanning outside the workspace `sprites/` directory.
- Supporting additional metadata formats or changing the Tauri/UI contract.
- Adding a configurable recursion depth or ignore-file behavior.

## Decisions

### Expose dependency path discovery from `lokate-core`

Core will expose
`sprite_catalog_dependency_paths(root: &Path) -> std::io::Result<Vec<PathBuf>>`.
It returns sorted workspace-relative paths for `.tpsheet`, `.png.meta`, and
`.png` files. `load_sprite_catalog` will filter and parse metadata from this
list, while the desktop backend will convert the same list into optional cache
dependencies. Keeping separate recursive walkers was rejected because the
catalog and fingerprint could drift again.

### Traverse physical directories with the standard library

A small depth-first traversal will recurse only when `DirEntry::file_type`
reports a real directory, and will include only real files. Symlinks and
junctions therefore remain outside traversal. Paths are sorted after discovery,
so filesystem enumeration order cannot affect catalog precedence or cache keys.
Using an ignore-aware walker was rejected because ignored Unity assets must
still be visible to Lokate and no new filtering policy is required.

### Preserve existing parse and merge stages

TexturePacker metadata continues to load before Unity metadata, allowing Unity
entries to overwrite only the same normalized image-path/name key. Metadata
parsers continue to resolve associated images relative to the metadata file's
parent directory, which naturally produces correct nested image paths and PNG
dimensions.

## Risks / Trade-offs

- [Very large sprite trees increase discovery cost] -> Filter during traversal
  and retain deterministic sorting; catalog results remain persistently cached.
- [Unreadable nested directories stop discovery] -> Preserve ordinary I/O error
  reporting rather than silently presenting an incomplete catalog.
- [Linked directories could escape the workspace or form cycles] -> Never
  recurse into entries whose file type is a symlink or junction.

## Migration Plan

No data migration is required. Deploying makes existing nested assets visible;
rollback restores flat discovery without modifying workspace files. Existing
sprite cache keys change when nested dependencies are present and rebuild
automatically.

## Open Questions

None.
