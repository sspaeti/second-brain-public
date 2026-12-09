# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Repository Overview

This is a public second brain website built with Hugo and the Quartz theme (v3). It automatically publishes Obsidian notes tagged with `#publish` from a private vault to a public website hosted at ssp.sh/brain.

## Architecture

- **Hugo Static Site**: Uses Hugo with Quartz theme for generating the public website
- **Content Processing**: Two utility systems process Obsidian notes:
  - Python scripts (`utils/find-publish-notes.py`) - legacy approach
  - Rust utility (`utils/obsidian-quartz/`) - current preferred approach
- **Link Generation**: Uses `hugo-obsidian` (forked version) to generate backlinks and graph connections
- **Mermaid**: ```` ```mermaid ```` fences → `layouts/_default/_markup/render-codeblock-mermaid.html` (always `<div class="mermaid-container" data-expandable><pre class="mermaid">`, renderer-agnostic; the fence text is emitted HTML-escaped, not `safeHTML`, or a `<br/>` label becomes a live element that `textContent` drops). `layouts/partials/head.html` inlines ONE lazy loader from `assets/js/diagrams-<renderer>.js`, chosen by `config.toml` `mermaidRenderer`: `pele` (current; https://pele.run, `pele@1` from jsDelivr, Obsidian's renderer, themed by `assets/styles/pele.scss` via `--pele-*` on `:root`/`[saved-theme="dark"]` mapped to the site tokens, so the theme toggle needs no re-render) or `mermaid` (`mermaid@11`, the previous block, kept verbatim; the blog `sspaeti-hugo-blog/layouts/partials/assets.html` still uses that range, bump majors together). Both expose `window.initMermaid` for SPA navigation; pele also `window.__rerenderDiagrams(root)`, which `assets/js/lightbox.js` calls on the cloned diagram so the overlay gets a full-width layout. Covered by `make test` (`diagram_renderer_*` in `hugo_render.rs`).
- **Brand menu**: right-click on the header logo (`.ssp-brand-logo`) opens a small menu with the media kit (`https://www.ssp.sh/media/`) and logo/portrait downloads; `assets/js/logo-menu.js` (in the brain-bundle after external-links) + `assets/styles/logo-menu.scss`. Both files are canonical here; the blog's `make sync-popover` (part of its `make prepare`) copies them to `sspaeti-hugo-blog/assets/js/logo-menu.js` / `assets/css/_logo-menu.scss`, so they use no Sass variables, stay pure ASCII and carry both dark selectors (`[saved-theme=dark]` here, `[theme=dark]` on the blog). Asset URLs are absolute on ssp.sh, so they 404 on a local brain server.
- **Margin sidenotes**: `assets/styles/sidenotes.scss` + `assets/js/sidenotes.js` move callouts and footnotes into the right gutter and the TOC/backlinks into the left gutter at ≥1420px (see README changelog 2026-09-09). The JS re-runs on `million:navigate`; opt out per note with `sidenotes: false`. Below 1420px callouts are inline blocks styled by `assets/styles/_callouts.scss` (mirrors the blog: tinted block, uppercase type word as a `::before` on the title `<p>`, 1px hairline; appended after `sidenotes.scss` in the bundle, so no `!important` there on properties the margin rules override).
- **Note status**: `obsidian-quartz note-status` (`utils/obsidian-quartz/src/note_status.rs`) classifies every note as `started` / `growing` / `evergreen` from `data/recent_updates.json` sessions + word count, or a `#garden/<level>` vault tag (→ `status` frontmatter via `file_utils.rs`). Writes `data/note_status.json` (rendered by `single.html` as the level word + merged popover, and by `page-list.html`) and `note_status_report.md` at the repo root (author-only, gitignored; never under `data/`, Hugo parses every file there). Thresholds: `config.toml` `noteStatus*`. Spec: `docs/superpowers/specs/2026-10-01-note-status-design.md`.
- **Wikilinks/embeds**: `layouts/partials/textprocessing.html` resolves `[[links]]` and `![[embeds]]` from the *rendered* `.Content`, so goldmark's typographer output (`&rsquo;`, `&amp;`, `<code>`) must be normalized back to source text before `.GetPage`/heading matching — `layouts/partials/wikitext-normalize.html` does that; heading anchors use `anchorize` (what Hugo builds `<h2 id>` from). Block refs (`#^id`) split blocks on blank lines, headings, and a text→`>` transition (a quote glued under an intro line is its own block; see README "Block boundaries" for the edge cases, incl. the list-item gap). Check a template change against the real site by diffing two `hugo -d` builds (old vs new partial); use `{{- -}}` trim markers inside the per-line loops or every page changes by whitespace. Covered by `make test` (see below); extend the fixtures when touching this file.
- **Deployment**: Static files generated to `public/`, checksum-synced into the gitignored mirror `public.last/` (keeps mtimes of unchanged files so rsync skips them), and uploaded via rsync from the mirror; `_img/` goes straight from `public/` with `--size-only`

## Core Commands

### Development and Building
```bash
# Start development server (full build + serve)
make serve

# Run Hugo development server only
make run

# Generate static site without serving
make hugo-generate

# Full deployment (build + upload)
make deploy
```

### Tests
```bash
# Render the fixture notes in utils/obsidian-quartz/tests/hugo-render/ with the real
# layouts and assert on the HTML (embeds, wikilinks, callouts) + obsidian-quartz unit tests
make test
```
Add a fixture line + assertion in `utils/obsidian-quartz/tests/hugo_render.rs` whenever an embed/callout/wikilink rendering bug is fixed.

### Content Processing
```bash
# Process notes using Rust utility (preferred)
make prepare

# Process notes using Python scripts (legacy)
make prepare-python
```

### Deployment
```bash
# Upload to server
make upload

# Quick upload without full rebuild
make upload-only
```

## Required Environment Variables

The content processing requires these environment variables:
- `secondbrain`: Path to private Obsidian vault
- `public_secondbrain`: Path to public content folder

**The private vault (`$secondbrain`, `~/Simon/SecondBrain/`) is off limits: never edit, write, or create files there.** Only `content/` in this repo may be changed. When a vault note needs an update, give the author the exact text to apply in the vault instead.

## Key Dependencies

- **Hugo**: Static site generator (`/usr/bin/hugo`)
- **hugo-obsidian**: Backlink generator (`/home/sspaeti/.go/bin/hugo-obsidian`)
- **obsidian-quartz**: Rust utility for content processing (built from `utils/obsidian-quartz/`)
- **Python dependencies**: For legacy scripts (pandoc, frontmatter)

## Content Processing Workflow

1. Notes tagged with `#publish` are identified in the private Obsidian vault
2. Content is processed to:
   - Convert first header to frontmatter
   - Generate social media preview images
   - Copy referenced images
   - Convert filenames to lowercase
3. `recent_updates.py` then `obsidian-quartz note-status` derive per-note change badges and the level word from git history
4. Hugo generates static site with backlinks and graph visualization
5. Site is deployed via rsync to `sspaeti@ssp.sh:~/www/ssp/brain`

## Important Notes

- The `hugo-obsidian` tool is a custom fork: https://github.com/sspaeti/hugo-obsidian
- Configuration prevents aliases for multi-word titles to avoid conflicts
- Link indexes are converted to lowercase for proper Hugo compatibility
- Git info is enabled for last modified dates