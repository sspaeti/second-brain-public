# Changelog

### 2027-01-01: Links to private hosts are stripped on publish

- **Filter** (`utils/obsidian-quartz/src/private_hosts.rs`): links to
  self-hosted services stay in the vault but are removed while copying to
  `content/`. `[text](url)` becomes `[text](#private)`, which `render-link.html`
  renders as an unclickable dashed link in the external-link pink
  (`a.internal-link.broken.private`); a bare URL is removed. `hugo-obsidian` skips
  `#private`, so it adds no graph edge. Done there
  and not in a Hugo template because `index.md`, RSS and the search indices are
  built from `content/` too.
- **Hosts** are listed in the gitignored `.private-hosts` (one per line,
  subdomains included, `#` comments), so the public code does not name them.
- **Guard**: `make check-private` runs before every upload and fails if a host
  is in `public/`, or if `.private-hosts` is missing.

### 2026-12-09: Block embeds of a quote no longer pull in the line above it

- **Bug**: `![[Note#^id]]` pointing at a blockquote or callout that opens
  directly under a text line (no blank line between) embedded the text line
  too, e.g. `Updated opinion ...:` + `> quote ^465c0c` showed the intro inside
  the quote. CommonMark and Obsidian treat the quote as its own block, so only
  the quote belongs in the embed.
- **Fix** (`layouts/partials/textprocessing.html`, block-reference branch): a
  `>` line that follows non-quote lines starts a new block. All three id
  placements work: `^id` at the end of the quote line, on the next line, or on
  its own line after a blank line. A plain line after quote lines still stays
  in the quote (lazy continuation), as in CommonMark.
- **Scope**: on the real site only the four pages embedding such quotes
  changed (`writing-books-with-ai-study`, `finding-flow`, `mini-retirements`,
  `vibe-coding`); every other page is byte-identical apart from whitespace.
  Fixtures `^qte111`…`^qte555` in `tests/hugo-render` cover it.

### 2026-10-28: Brand menu on right-click of the logo

- **Logo menu**: a right-click on the ssp.sh logo in the header opens a small
  brand menu (media kit at ssp.sh/media/, download logo PNG, download portrait)
  instead of the browser's context menu, like Vercel or Linear. Left click still
  goes to ssp.sh; a second right-click on the open menu shows the native one;
  Escape, click outside, scroll or choosing an item closes it. Survives SPA
  navigation (the menu re-attaches to the body if the router replaced it).
- **Shared with the blog**: `assets/js/logo-menu.js` (brain-bundle, after
  external-links) and `assets/styles/logo-menu.scss` are canonical here; the
  blog's `make sync-popover` copies them like the popover and search assets.
  The stylesheet uses literal palette values and both dark selectors so it
  needs no site tokens.

### 2026-10-24: Pele renders mermaid fences

- **Diagrams**: ```` ```mermaid ```` fences are now drawn by
  [pele](https://pele.run) (Obsidian's Mermaid renderer: 230 kB gzip instead of
  1.6 MB, synchronous, no dependencies) instead of mermaid.js. Same fence, same
  markup, same lazy loading (the library is only fetched on pages that have a
  diagram, first load and SPA navigation alike), so Lighthouse on diagram-free
  pages is untouched and diagram pages load less. The look is pele's own layout,
  the same one the vault shows in Obsidian.
- **Switch**: `config.toml` `mermaidRenderer = "pele"` | `"mermaid"` (absent =
  mermaid). `head.html` emits only the chosen engine's loader; the mermaid.js
  block is kept verbatim so flipping back is one line. The blog stays on
  mermaid@11.
- **Theme**: `assets/styles/pele.scss` maps pele's `--pele-*` variables to the
  site tokens (`--light`, `--gray`, `--tertiary`, `--outlinegray`, badge
  colours; blog table/hashtag values where the brain has no token), so diagrams
  follow the light/dark toggle instantly without a re-render (mermaid.js had to
  re-render with a flash).
- **Expand**: the lightbox clones the diagram as before and, under pele, calls
  `window.__rerenderDiagrams` on the clone so the overlay gets a layout for its
  own width (992 px inline → 1400 px overlay on the pollmd note).
- **Gantt width**: pele draws gantt charts at a fixed 800 px (`gantt.useWidth`)
  and only shrinks them to the container, where mermaid.js stretched them to
  100 %. The loader passes a very large `useWidth`, so pele's cap to the
  container wins and gantts fill the card (992 px) and the overlay (1400 px).
- **Centering**: a diagram narrower than the card is centered (`pele.scss`).
  Neither engine stretches past natural size; mermaid.js only looked
  full-width because its roomier layout usually exceeded the card and was
  capped, pele packs tighter and would sit left-aligned otherwise.
- **OG images from mermaid**: `ogimage: mermaid` previews are now drawn by pele
  too (`utils/pele-og/render.mjs`, pele vendored in `utils/pele-og/vendor/`, no
  install; `rsvg-convert` rasterises, ImageMagick composites as before), so the
  social image shows the same diagram as the page, in the site's dark palette.
  Replaces `mmdc` (mermaid-cli, headless Chromium). Existing images are kept
  unless regenerated: `make og-mermaid-regen`. Vendored copy refresh:
  `make update-pele-og`.
- **Note colours**: `assets/styles/diagram-classes.scss` re-themes the classDef
  classes notes use (medallion `platinum` subgraph, lifecycle, duckdb, neomd, rag,
  and medallion's `classDef default fill:#f9f9f9` by hex): pele keeps the mermaid
  class on each node/cluster, so one hue per class is mixed into the card
  background with the theme text on top. The vault's classDef lines stay as
  they are (Obsidian and mermaid.js keep their colours). Same mechanism as the
  blog and the book (`dedp/assets/pele/README.md`).
- **Fence hook**: `render-codeblock-mermaid.html` now emits the fence text
  HTML-escaped (Hugo's default; it used `safeHTML`). A `<br/>` inside a label had
  become a live `<br>` element in the `<pre>`, which `el.textContent` drops, so
  labels ran together under both renderers. This changes the mermaid.js path too,
  as a fix: multi-line labels now break there as well.
- **Structure**: the two loaders live in `assets/js/diagrams-pele.js` and
  `assets/js/diagrams-mermaid.js`; `head.html` only picks one and inlines it, so
  the page still makes no extra request.
- **Tests**: `hugo_render.rs` `diagram_renderer_pele_by_config` /
  `diagram_renderer_mermaid_fallback` / `..._empty_value_falls_back_to_mermaid`
  build the `diagram.md` fixture with each config value and assert the loader,
  the hooks, the escaped `<br/>` and the bundled CSS.

### 2026-10-24: Expand button on note images

- **Images**: every note image (`![[embed]]`, `![](md)`, external URLs) gets
  the same hover-revealed top-right expand button as mermaid diagrams, and a
  plain click on the picture opens it too. The overlay loads the original file
  (`data-full`), not the srcset variant the page picked, and in image mode
  (`.lightbox-overlay.is-image`) drops the padded card: the picture sits on the
  dark backdrop at native size up to the viewport width and a tall screenshot
  scrolls (the mermaid card stays, its text needs a background, and is capped
  at 1400px, which had left a big-screen image stranded in the middle). Same
  UX as the blog's `render-image.html` / `imgproc`. Embeds with an explicit width below 200px
  (icons, badges) are left alone. `partials/responsive-image.html`,
  `_markup/render-image.html`, `assets/js/lightbox.js`, `.img-expandable` in
  `custom.scss`; fixture + assertions in `tests/hugo_render.rs`.


### 2026-10-06: Heading embeds match the way Obsidian writes them

- **Embeds**: `![[Note#Heading]]` now finds its section by Hugo's heading id
  (`anchorize`) instead of the exact heading text. Obsidian drops `:`, `#`,
  `|`, `^`, `[` and `]` when it writes a heading link, so
  `![[Convert Markdown to Rich Text (Google Docs)#Paste from Markdown Google Docs]]`
  never equalled the heading `Paste from Markdown: Google Docs` and collapsed
  to a bare link. Both sides lose the same punctuation under `anchorize`, and
  it is the id the embed's link already jumped to. Apostrophes, commas, `?`,
  quotes, `/`, `&`, parens and inline `code` in headings keep working
  (`layouts/partials/textprocessing.html`; fixtures + assertions in
  `utils/obsidian-quartz/tests/hugo_render.rs`). Full-site rebuild diffed
  against the previous build: only the Google Docs note changed.

### 2026-10-04: Fresh notes start as `started`

- **Note status**: a note created in the vault within the last 30 days
  (`createddate`, not the publish date) with fewer than 300 words is `started`,
  whatever its edit history. Before, a 173-word note written and published on
  the same day was `growing` on day one: the rules only knew "short" and
  "tended", not "new". The popover sentence names it (`created yesterday ·`);
  the note ages into `growing` by itself. `config.toml`: `noteStatusFreshDays`,
  `noteStatusFreshWords`; `data/note_status.json` gains `age_days`.
  Flipped 4 existing notes from growing to started on the day of the change.

### 2026-10-01: Note status on every note: started / growing / evergreen

- **Meta line**: the "recently updated" label is now the note's level word
  (`started`, `growing`, `evergreen`), same dotted underline, on every note.
  Hover/tap opens one popover: what the level means, how it was decided
  ("Estimated from edit history · 23 sessions over 2 years · 3,120 words" or
  "Set by author"), a link to the taxonomy note, then the recent-changes list
  that was already there. Recent Notes rows and link hover cards show the word.
  Below 640px the tapped popover is a bottom sheet.
- **Build**: new `obsidian-quartz note-status` (Rust, `utils/obsidian-quartz/src/note_status.rs`)
  runs in `make prepare` after `recent_updates.py`, joins its sessions with
  word counts, writes `data/note_status.json` for Hugo and a gitignored
  `note_status_report.md` at the repo root for me (manual-vs-git
  disagreements first; not under `data/`, Hugo tries to parse every file there).
  Thresholds in `config.toml` (`noteStatus*`). Rules: evergreen = >= 600 words,
  >= 5 edit sessions, >= 180 days between first and last; started = < 50 words,
  or < 120 words with every edit inside the first 30 days; else growing. A
  one-off Jev pass over all 699 notes (not part of the build) tuned the started
  rule: the first draft (`<= 1 session`) called 43 three-word notes growing
  because a same-week fix commit counted as tending.
- **Vault override**: `#garden/started|growing|evergreen` on a note's `Tags:`
  line becomes `status:` / `status_source: manual` in the published frontmatter
  and wins over the heuristic. Old emoji status tags stay ignored.
- **Performance**: no new request or asset; Lighthouse before/after on
  `will-ai-replace-humans/` mobile 95 -> 95/96 (two runs), desktop 100 -> 100,
  TBT 70 ms -> 30-100 ms (run-to-run noise); the note page grows by the ~400
  byte status section.
- Spec: `docs/superpowers/specs/2026-10-01-note-status-design.md`.
### 2026-09-29: Quieter colour: monochrome "recently updated" marker, no per-topic card bars

- **Note meta line**: the "recently updated" marker was a green dot with a
  halo (`--badge-new`, inherited from the NEW pill in Recent Notes) plus a
  blue label, three hues on one line of metadata. Now the dot is gone: the
  label sits after the same " · " separator as the other meta items, in the
  muted meta text colour. Green/red stay only inside the popover for the
  `+added / −removed` word counts, where they carry meaning.
- **Home page topic cards** (`_index.md`): dropped the nine hand-picked
  `border-left` hues (`.topic-card.data-engineering` … `.other`, half of them
  outside kanagawa). The `h3` underline in `--secondary` already gives every
  card the theme accent. The topic classes stay in the markup, unused. Also
  zeroed the global 2rem `h3` top margin inside the card, which left a hole
  above the title.

### 2026-09-22: Wikilinks/embeds with apostrophes resolve again; Hugo render tests (`make test`)

`![[AI Writing#If You Start Writing Today, There's no way …]]` rendered as a
bare link instead of a transclusion, `[[Don't Go Dark]]`-style links were
"broken", and heading anchors came out as `#…therersquos…`. Not the comma: the
apostrophe. `textprocessing.html` finds `[[links]]`/`![[embeds]]` in the
*rendered* `.Content`, where goldmark's typographer has already turned `'` into
`&rsquo;` (likewise `"`, `--`, `...`, `&` → `&amp;`, `` `code` `` → `<code>`).
That text never equalled the raw note title or heading it was matched against.

- **`layouts/partials/wikitext-normalize.html`** (new): turns rendered link
  text back into source text (decode entities, map typographic quotes/dashes
  back, drop inline tags). Applied to the note key and anchor of every embed
  and wikilink before `.GetPage`/the heading scan, and to both sides of the
  heading comparison. Display text keeps the rendered form. File names that
  themselves contain `–`/`…` (e.g. `Getting the Data – Scraping`) get a second
  `.GetPage` with only the entities decoded.
- **Heading anchors use `anchorize`** (the function Hugo builds `<h2 id>` from)
  instead of `urlize`, so `#10.-knowledge…`, `#macos/linux`, `#a-vs.-b` and
  `#data-warehousing-olap` now match the real ids (`#10-knowledge…`,
  `#macoslinux`, `#a-vs-b`, `#data-warehousing--olap`). Block ids stay `#abc123`.
- Bonus: titles with `&` (`[[Notebook & Desktops for Linux]]`) resolve too.
- **Tests**: `make test` → `cargo test` in `utils/obsidian-quartz`, whose
  `tests/hugo_render.rs` builds the fixture notes in `tests/hugo-render/content`
  with the real layouts (`hugo --config config.toml,…/hugo-render/config.toml`,
  which only swaps the content mount) and asserts on the HTML: heading / block /
  whole-note embeds, embedded callouts flattened, apostrophe + en-dash +
  `&` + inline-code titles and headings, block-id anchors, `[[…]]` inside
  code left alone, image embeds, plain blockquote vs `[!note]` / `[!warning]-`
  / `[!tip]+` callouts, balanced `<blockquote>` tags. Add a fixture line and an
  assertion whenever an embed/callout/wikilink bug is fixed.
- Verified with a full before/after diff of `public/`: only the links above
  changed (plus whitespace).

### 2026-09-14: Faster `make deploy` (same output, ~60 s → ~20 s)

Pure pipeline optimisation, nothing on the site changes:

- **Upload from a mtime-preserving mirror** (`public.last/`, gitignored).
  Hugo rewrites every output file, so rsync's size+mtime quick check failed
  on all ~5,300 files and the server re-read and rewrote ~570 MB per deploy —
  the part that grew with every page and image. `make upload-mirror` now syncs
  `public/` into the mirror by checksum without `-t`: unchanged files keep
  their old mtime, changed ones get a new one, content stays byte-identical
  (`rsync -rcn public/ public.last/` lists nothing). Uploading from the mirror
  lets rsync skip everything unchanged with no server-side hashing (0.2 s
  locally). Same file list, same `--delete`, same protect filters as before;
  the first upload after creating the mirror is a full one.
- **`prepare` and `bsky-index` run concurrently** (`make -j2`). They are
  independent (vault + git vs. Bluesky API); Hugo reads `data/bsky_posts.json`
  so only `hugo-generate` waits for both. Hides `prepare` (~5 s) inside the
  ~14 s feed walk.
- **Single Hugo build**: `hugo --gc && hugo` built twice; the second build was
  byte-identical, dropped.
- Server host in the rsync targets is `ssp.sh` (same machine as `sspaeti.com`).

### 2026-09-13: Smaller image variants, syntax CSS folded into the bundle

Last two Lighthouse leftovers on image-heavy notes ("Improve image delivery",
mobile 88):

- **640 / 960 px srcset variants** (`layouts/partials/responsive-image.html`).
  With only 800/1200/1600 a phone (412 px x DPR 2.6 = ~950 px wanted) and the
  ~960 px desktop slot both downloaded the 1200w file. The candidate list is now
  640 / 800 / 960 / 1200 / 1600; the 15 % "only if smaller than the original"
  filter and `Lanczos q92` are unchanged. First build adds two `Resize` calls per
  image, cached in `resources/_gen` afterwards.
- **Syntax-highlight themes in `styles.css`** (`layouts/partials/head.html`,
  `assets/js/darkmode.js`). `_light_syntax.scss` was a second render-blocking
  `<link id="theme-link">` (~130 ms on PSI mobile) that the toggle swapped for
  `_dark_syntax`. Both now ride in the single bundle, the light rules scoped by
  `:root:not([saved-theme="dark"])`, the dark ones by `[saved-theme="dark"]`.
  The scopes are mutually exclusive on purpose: the light theme colours tokens
  (`.n`, `.p`, `.l`, ...) that the dark theme leaves to inherit from `.chroma`,
  so a plain light-then-dark cascade would have painted them `#111` on the dark
  background. `darkmode.js` only sets the attribute now. The two source files
  stay separate (chroma output); no attribute (JS off) = light, as before.

### 2026-09-10: Responsive note images, code-fence guard, per-note accessibility

Follow-up to the Lighthouse pass below, triggered by an image-heavy note
(`managing-my-business-with-obsidian`) that scored 88 desktop performance /
85 accessibility / 92 SEO in the user's browser. Part of that 88 was a browser
extension injecting ad-tech into the run; measured clean the page was already
99/100 on performance. The site-side items were real and are fixed for every
note:

- **Responsive images** (`layouts/partials/responsive-image.html`, used by the
  `![[image]]` embed branch in `textprocessing.html` and by
  `_markup/render-image.html`). Note images live flat in `content/` (no page
  bundles), so `config.toml` now mounts `content/` a second time under
  `assets/notes`; that makes them Hugo resources and `resources.Get "notes/…"`
  + `.Resize` work. Raster images wider than 800 px get 800 / 1200 / 1600 px
  WebP variants (`srcset`, `sizes="(max-width: 900px) 100vw, 840px"`) with the
  original as the largest candidate; every processed image carries
  `width`/`height` (no layout shift; `img { height: auto }` in `base.scss`).
  The first image of a note loads `eager` + `fetchpriority=high` (it is usually
  the LCP element), the rest stay lazy. `![[img|400]]` / `![[img|353x116]]` still
  set the width; any other alias becomes the `alt` text, otherwise `alt=""`.
  SVG, GIF, external and missing files fall back to the plain `<img>`.
  Variants are content-hashed under `resources/_gen/images/` (~90 MB, 1,100+
  files, ~40 s on a cold build, ~1 s warm); `hugo-generate` now only wipes
  `resources/_gen/assets` so deploys keep the cache. The published variants land
  in `public/notes/` (~60 MB, uploaded once by rsync).
- **Code-fence guard fixed** (`textprocessing.html`): the "is this wikilink
  inside a code block" check used `` ```[^`]+``` ``, which fails on any fence
  containing inline backticks — then it paired the *closing* fence with the next
  opening one and treated the prose in between as code, so real wikilinks and
  image embeds there were never rendered (e.g. `obsidian-webclipper`). Now
  `(?s)```.*?```. The comparison also `htmlUnescape`s the link, so a wikilink
  with quotes or `<`/`>` (a Templater expression in a fence) is recognised too.
- **Accessibility**: copy button gets `aria-label`; the "recently updated"
  control's accessible name now contains its visible text; webmention
  reactions are `<li>`s (a `<ul>` had `<a>` children); contrast: broken
  internal links (light opacity .5→.65, dark .7→.85), callout titles in dark
  mode use the body text colour (peach `--dark` on the dark accents was 3.2:1),
  code line numbers (#7f7f7f → #6d6d6d light / #8d8d8d dark), the note meta
  line (`--global-font-secondary-color` #939090 → #727070), the
  `--badge-upd` label (#658594 → #587381 light, `--secondary` dark), the
  webmentions heading (`--secondary-aa`) and the whole light syntax palette
  (`_light_syntax.scss`, monokailight): every token colour darkened along its
  own hue until it reaches 4.8:1 on the #f0f0f0 code-block background (they
  were 2.5–3.6:1; the originals are in git history).
- **Small SEO/structure fixes**: every page without a summary (tags, sections)
  now falls back to the site description for its meta description
  (`head.html`); the tags overview uses one `h1` and `h2.tag-title` per tag
  (was `h1` per tag, so the note list's `h3`s skipped a level).
- **Not changed (your call)**: in light mode the peach accent `--secondary`
  (#FF5D62) is 2.8:1 wherever it is used as *text* on the card — tag pills,
  backlink/section-list links, the webmentions heading. Prose links were
  already restyled (grey + underline) and pass; dark mode passes everywhere.
  Fixing the rest means a dedicated light link colour (e.g. Kanagawa
  `#BD3A40`, 5.2:1 on the card and 4.8:1 on the tag pills) applied only to
  text uses, keeping #FF5D62 for borders, buttons and the header title. Until
  then note pages score 97 accessibility in light mode, 100 in dark.
- **File-name edge cases in image embeds** (`textprocessing.html`): the
  wikilink text comes from rendered HTML, so `&` arrives as `&amp;` and
  `_name_` as `<em>name</em>`. The embed branch now `htmlUnescape`s the path
  and restores `_`/`__` from `<em>`/`<strong>`, so
  `![[img_Notebook & Desktops…]]` and `![[CDP _Customer Data Platform_-…]]`
  resolve to their files (the second was a broken `<img>` before).
- **Regression check against the pre-session build**: built commit `b024b49`
  (before any of today's changes) with the same `content/` and indices and
  structurally diffed all 1,031 pages (links with class/href, image/video/
  iframe sources, callout classes, transclusions, footnotes, tables, BASE
  tables, mermaid, gallery, badges, headings, meta, visible text). Apart from
  the intended attribute changes, the only differences are: 5 pages that lose
  wikilink-turned-links *inside code blocks* (the fence fix), 2 pages that
  gain an image/link that the old fence pairing had swallowed, 1 page whose
  broken `<img>` is now valid, and 20 tag/section pages that gained a meta
  description. A headless-browser run of every README feature (block and
  heading transclusions with back-links, sidenotes, YouTube embed, mp4
  player, gallery + Lightbox2, mermaid + expand, tables, callouts, copy
  buttons, TOC scrollspy, BASE table, frontmatter aliases, `[[image]]` links
  with image popover, popover previews, raw `index.md`, RSS guid, sitemap,
  unified search + filters, graph legend, `?ref=` links, theme persistence,
  DE-vault icon, tags overview, og:image) passes 45/45.
- **Known, pre-existing, not changed**: a `![[Note#Heading]]` transclusion
  *inside* a code fence (daily-notes template) is still expanded, because the
  transclusion pre-pass has no fence guard; and no note uses real footnote
  syntax (`[^1]:` definitions), so the footnote → sidenote path has no live
  instance to test.
- **Blurry images after the first deploy, fixed the same evening**: the first
  version declared `sizes="… 840px"`, but the article column is 992–1898 px on
  wide screens (margin-sidenotes layout), so browsers picked the 1200 px
  variant and stretched it. `sizes` is now measured per breakpoint
  (`(max-width: 1299px) 88vw, (max-width: 1419px) 820px, 75vw`, each a slight
  overestimate so the browser rounds *up*), variants are resampled with
  Lanczos at q92 instead of Hugo's default Box filter at q80, and the original
  file stays the largest candidate — so a generated variant is only ever shown
  at or below its own pixel width, and Retina/wide screens get the original as
  before. Verified at 14 viewport × pixel-ratio combinations.
- **Variants only when they actually save bytes**: the vault images are
  already lossy WebP (Obsidian converts on paste), so a downscaled re-encode
  is often *not* smaller than the original — site-wide the 1600 px variants
  were a median 97 % of the original's size, and for a 2517 px Zen-Mode
  screenshot the 1600 px variant was 141 KB against a 124 KB original. The
  partial now compares bytes and only lists a variant that is at least 15 %
  smaller; otherwise the browser gets the original, which is lighter *and*
  sharper. Result: 1068 variants instead of 1740 (94 MB instead of 157 MB
  under `/notes/`), and every slot wider than ~1200 px, i.e. a 1920 px or
  27" monitor, now receives the original file.
- **Image cache behaviour**: variants are named by a content hash
  (`…_hu_<hash>.webp`), so replacing or editing an image regenerates its
  variants on the next build and the page points at the new names; `hugo
  --gc` (part of `make run` / `hugo-generate`) deletes the stale ones from
  `resources/_gen/images`. `make upload` keeps old variants on the server
  (`--filter='P /notes/***'`, like `/js/` and `/styles/`) so CDN-cached HTML
  never points at a deleted file; `upload-clean` removes them.
- **Verified** (local gzip build, Lighthouse 13.4): the note is 100/100/100/100
  desktop and 97/100/100/100 mobile in dark mode (97 accessibility in light,
  see above); home unchanged at 100 desktop / 96 mobile in both themes; the
  tags page went from 94/92 to 100/100 (accessibility/SEO). Smoke test passes. Internal-link count across all 994 pages:
  +1 (the webclipper note), no other page changed.
- **Files**: `config.toml`, `layouts/partials/{responsive-image,textprocessing,single}.html`,
  `layouts/_default/_markup/render-image.html`, `assets/js/{clipboard,webmention}.js`,
  `assets/styles/{base,custom,_callouts,_dark_syntax,_light_syntax}.scss`, `Makefile`

### 2026-09-10: Lighthouse 100 (desktop) / 95 (mobile) — loading order, lazy libraries, contrast

PageSpeed read mobile 63 / desktop 83 performance and 85 accessibility. Local
Lighthouse 13.4 on a gzip build now gives desktop 100/100/100/100 and mobile
95/100/100/100 (performance, accessibility, best practices, SEO), in light and
dark mode, with every feature exercised by a headless smoke test (popover,
Ctrl+K search, lazy graph + lightbox, SPA navigation, sidenotes, KaTeX,
mermaid, theme toggle, burger menu). No feature was removed; things load later.

**Performance** (`layouts/partials/head.html` unless noted)
- **One deferred bundle instead of ~12 synchronous scripts.** `util`,
  `toc-scrollspy`, `show-more-notes`, `sidenotes`, floating-ui core/dom,
  `popover-v2`, `code-title`, `clipboard`, `callouts`, `external-links` and
  `lightbox` are joined with `;\n` (`resources.FromString`, not `Concat`, so
  ASI can't bite) into `js/brain-bundle.<hash>.min.js`, loaded with `defer`.
  `darkmode.js` is the one script that must run before first paint (theme
  attribute + syntax stylesheet swap) and is now inlined. `popover-v2.css` and
  `search-modal.css` ride inside the main stylesheet. Source files are
  untouched, so the blog/book `sync-popover` copies still work.
- **KaTeX on demand** (`partials/katex.html`): the CSS was a render-blocking
  jsdelivr request on every page (~0.8 s of FCP on mobile). `window.__renderMath(doc)`
  injects the same pinned version + SRI hashes only when the page text contains
  `$`, then renders with the unchanged delimiters; `init()` calls it.
- **d3 + graph.js + the link/content indices load when the graph scrolls into
  view** (`__whenGraphVisible`, `__loadGraphLibs`, `__fetchGraphData`; 400px
  root margin). `graph.js` still does `await fetchData` — the promise now
  resolves once someone calls `__fetchGraphData()`. Saved ~1.2 MB and the d3
  force simulation (~0.9 s main thread on mobile) from every page load.
  `lightbox.js` awaits the loader before drawing the expanded graph. The v1
  search / v1 popover config paths keep the eager fetch.
- **ALTCHA captcha script is injected when the newsletter form scrolls near
  the viewport** (`__lazyAltcha`, called from `render()` so SPA-swapped forms
  get it too). `hidelogo` on the widget also removes the `aria-hidden` yet
  focusable altcha.org link.
- **Third-party origins removed from the load path**: Million router is
  self-hosted (`static/js/million-1.11.5/router.js`, `router.mjs` + chunks
  bundled with esbuild; unpkg had outages), flexsearch 0.7.21 is self-hosted
  (`assets/js/flexsearch.bundle.js`, verified against the old SRI hash),
  GoatCounter uses an explicit `https://`. Only analytics and the on-demand
  libs are external now.
- **Iosevka trimmed** (`make fonts-subset`, `static/fonts/woff2/iosevka-*.woff2`,
  sources in `utils/fonts/iosevka-src/`, see `utils/fonts/README.md`): the
  Iosevka 20.0.0 files shipped since 2026-07 minus the cvXX/ssXX
  stylistic-variant glyphs that no stylesheet enables (keeps `calt`, `dlig`,
  numeral features and, importantly, `NWID`/`WWID` — without those Chrome
  renders ~200 arrow / box-drawing / block glyphs differently). Every one of
  the 975 codepoints rasterises identically to the old file (verified per
  glyph in Chrome), 146 KB -> 67 KB per face. Each face is additionally split
  by `unicode-range` in `base.scss`: a ~46 KB `iosevka-*-latin.woff2` (Latin,
  punctuation, currency, arrows — what a normal page needs; the regular one is
  preloaded) and the 67 KB face for math / box drawing / PUA glyphs, fetched
  only on pages that use them. Not regenerated from the `-full` builds: those
  are a different Iosevka build whose arrows and box drawing differ. The blog
  (`make sync-fonts` there) copies the eight files, so both sites are
  byte-identical.
- `webmention.js` moved to `assets/js/` (minified, hashed);
  `logo_ssp_main.png` (19 KB, 150px) -> `logo_ssp_main.webp` (3.5 KB, 114px
  for the 38px slot at 3x); `.htaccess` sets 1-year immutable caching for
  hashed assets and 30 days for fonts (the Bunny pull zone may override).

**Accessibility** (`assets/styles/custom.scss`, layouts)
- `<main class="singlePage">` on every layout (the SPA router and all CSS
  select by class, so nothing else changed); `aria-label` on the header brand
  link (its text is `display:none` below 768px) and on the newsletter icon.
- Contrast to WCAG AA in both themes: new `--secondary-aa` token (light
  `#E0404A`, dark = `--secondary`) for large headings on the light card
  (header title, nav/topic/principle cards); dark `--secondary` `#658594` ->
  `#7093A3` (was 4.15:1 on the card, 4.48:1 on the body; now 4.97 / 5.37);
  newsletter footer label `#C34043` (light) and dark text on the button;
  Hacker News banner `#b54600` (light) with an underlined link; note-list
  dates and the "Show more" count slightly less transparent in light mode.

**Not done / limits**: mobile 95 is bound by the HTML -> stylesheet -> paint
round trips on Lighthouse's simulated slow 4G (FCP 2.0 s, LCP 2.7 s); the
next step would be inlining critical CSS, which is not worth the per-page
weight here. The v2 search index (1.8 MB gz) is still prefetched in an idle
slot after load so the first keystroke is instant; it does not affect the
score.

- **Files**: `layouts/partials/{head,katex,graph,search,header,newsletter,newsletter-footer,goat-counter}.html`,
  `layouts/{index,404}.html`, `layouts/_default/{single,section,taxonomy}.html`,
  `layouts/tags/term.html`, `layouts/shortcodes/newsletter-hero.html`,
  `assets/js/{lightbox,router,webmention,flexsearch.bundle}.js`,
  `static/js/million-1.11.5/router.js`, `assets/styles/custom.scss`,
  `static/fonts/woff2/iosevka-*.woff2`, `static/logo_ssp_main.webp`,
  `static/.htaccess`, `Makefile`

### 2026-09-09: Callouts and footnotes as margin sidenotes; TOC + backlinks in the left gutter

On viewports ≥ 1420px every callout (`> [!note] …`) and footnote leaves the
text and renders as a small note outside the card on the right, in the style
of the Obsidian *sidenote-callout* plugin (vertical type label + 2px accent
bar, no box). A hairline stub stays below the source paragraph; hovering stub,
note or paragraph highlights all three. To make room, the table of contents and
backlinks move from inside the card to the left gutter (still sticky and
scrollable), and backlinks are now a collapsible `<details>` like the TOC.
Below 1420px nothing changes. Mirrors the same feature on the blog
(`../sspaeti-hugo-blog`, spec in its `docs/superpowers/specs/2026-09-09-margin-sidenotes-design.md`).

- **`assets/styles/sidenotes.scss`** (no underscore on purpose: `head.html`
  compiles `styles/[!_]*.scss` separately, so the file is self-contained and
  uses only the theme's CSS variables). One `min-width: 1420px` media query:
  card margins `max(12vw, 280px)`, `.side-gutter` absolute in the left gutter
  spanning the card height (keeps `.backlinks-container` sticky), notes
  `position: absolute` right of the card, type aliases (tip/hint → important…)
  mapped to `--callout-<group>` colours.
- **`assets/js/sidenotes.js`** (added to the base `$scripts` in `head.html`):
  inserts the stub markers, builds margin notes from the `.footnotes` list,
  sets each note's `top` and resolves overlap, hover linking, `#fn:N` deep
  links. `init()` is idempotent and re-runs on `million:navigate` because the
  SPA router swaps `.singlePage`.
- **`layouts/_default/single.html`**: `sn-on` class on `.singlePage` (opt out
  per note with `sidenotes: false`), `.side-gutter` wrapper around the sidebar.
- **`layouts/partials/backlinks.html`** + `base.scss`: backlinks as
  `<details open>` with the TOC's summary styling and indent.
- **Gotchas**: text colour is set explicitly (`var(--gray)`) — the theme
  colours `p`/`li`, not containers, so `inherit` renders black in dark mode.
  Floats were rejected for note placement (any following `overflow:auto` block
  drops below the float). Empty-title callouts (`<p><br>body</p>`) are flagged
  `sn-notitle` and shown as body text; `tldr`/`faq`/`seealso` get readable
  labels.

### 2026-08-25: Local mp4 video embeds render as players

`![[video.mp4]]` — the notation Obsidian plays natively — used to render as a
broken `<img>` on the site, and the mp4 never even reached the public folder.
Two independent breaks, both fixed:

- **Videos are now copied from the vault** (`utils/obsidian-quartz/src/main.rs`):
  `build_images_map` only indexed `png`/`jpg`/`gif`/`webp`, so an mp4 matched the
  wikilink-asset regex in `file_utils.rs` (which already listed `mp4`) but the
  map lookup failed silently and nothing was copied. The map now also indexes
  `jpeg`, `svg`, and `mp4`, bringing it in line with the regex.
- **Embeds render as `<video>`** (`layouts/partials/textprocessing.html`): the
  `![[...]]` embed branch emitted `<img src="...">` for every extension —
  browsers show a broken-image icon for an mp4 in `<img>`. Paths ending in
  `.mp4` now emit `<video controls preload="metadata">` with a `<source>` tag
  (`max-width: 100%`); an optional `![[video.mp4|400]]` width is passed through.
  All other embeds take the unchanged `<img>` path, and the YouTube iframe
  handling in `render-image.html` is untouched.
- **Verified**: 3 vault mp4s now copied and all 3 referencing pages render
  `<video>`; zero `<img src="*.mp4">` left in `public/`; no diffs in any other
  published note.
- **Files**: `utils/obsidian-quartz/src/main.rs`,
  `layouts/partials/textprocessing.html`.

### 2026-08-21: Embeds create backlinks; heading transclusions drop the footer

Two fixes around Obsidian embeds (`![[…]]`):

- **Embeds now count as backlinks** (`utils/hugo-obsidian/parse.go`): an embed
  like `![[Note#Heading]]` never appeared in the link index — goldmark's image
  parser eats the leading `![`, so the wikilink extension never saw it and no
  `<a>` was produced. Fixed by rewriting `![[` → `[[` before conversion, for
  link extraction only. Image embeds (`![[img.webp]]`, PNG/JPG/…) are still
  excluded by the existing extension `filter()`, so nothing new leaks into the
  graph. Full before/after diff of `linkIndex.json`: 0 links removed, 34
  note-embed links added. See
  [utils/hugo-obsidian/README.md](./utils/hugo-obsidian/README.md) changelog.
- **Heading transclusions strip the note footer**
  (`layouts/partials/textprocessing.html`): the `---` +
  `Origin:/Source:/References:` footer strip (and stray `^blockid` cleanup)
  only ran for whole-note embeds. A heading reference whose section runs to the
  end of the note (no later same-or-higher heading) dragged the footer into the
  transcluded quote. The heading-reference branch now applies the same two
  strips as the whole-note branch.

### 2026-08-18: Frontmatter aliases publish redirects again

`aliases:` in a note's frontmatter now produces working URLs. `dag.md` with
`aliases: Directed Acyclic Graphs, Directed Acyclic Graphs (DAGs)` publishes
`/brain/directed-acyclic-graphs` and `/brain/directed-acyclic-graphs-dags`, both
redirecting to `/brain/dag`. 293 alias URLs across 189 notes, generated on every
`make prepare` — no more hand-maintaining `static/.htaccess` for renames that a
note already declares an alias for.

- **Why it was off**: Obsidian writes aliases as ONE comma-separated scalar
  (`aliases: OLAP, OLAP Cubes`). Hugo casts a scalar via `strings.Fields`, i.e.
  splits on **whitespace**, so that line published `/OLAP/`, `/OLAP,/` and
  `/Cubes/`. Hugo writes an alias page with no conflict check, so on a
  case-insensitive filesystem `/OLAP/` overwrote the real `olap` note with a
  redirect. Hence `disableAliases = true`.
- **Hugo never slugifies an alias** — it uses the string verbatim and ignores
  `disablePathToLower`. A correct YAML list alone would publish
  `/brain/Directed Acyclic Graphs/`, so the canonical slug rules have to be
  applied before Hugo sees them.
- **What changed**:
  - `utils/obsidian-quartz/src/slug.rs` (new) — the crate's single copy of
    `UnicodeSanitize`, moved out of `enrich_with_blog.rs` (which re-exports it,
    so `merge_search_index` / `enrich_with_memories` are untouched). Adds
    `brain_slug()` for one URL segment: lowercase, fold `/` and `\` to `-`,
    sanitize. Unit tests pin it to real published note URLs.
  - `file_utils.rs` — splits the alias scalar on `,`, slugs each entry, dedupes,
    and emits a real YAML list (`aliases: [a, b]`, flow style like `tags`). The
    key is matched case-insensitively: `aws s3.md` used `Aliases:`, which Hugo
    honours and an exact-match lookup would have skipped.
  - Self-collisions dropped while writing: `olap.md` aliasing `OLAP` would
    overwrite itself with a redirect. 8 notes lost their alias line this way
    (`quartz`, `todays office`, `pl-sql`, …); `olap` keeps `olap-cubes`.
  - `file_utils.rs::resolve_alias_collisions` — post-pass over `content/` once
    every note exists, since a clash between two notes can't be seen one file at
    a time. Real notes always beat aliases; between two notes the first in sorted
    filename order wins.
  - **A collision fails the build.** The losing alias is stripped from `content/`
    first (so Hugo can never overwrite a real note with a redirect), then
    `make prepare` exits non-zero, which stops `make serve` and `make deploy`
    before `hugo-generate`/`upload` run. An alias is a URL someone may already
    have linked — dropping it and deploying anyway is how a URL dies unnoticed.
    The error names both notes and the contested `/brain/` path. Fix it in the
    vault (`content/` is regenerated every build): drop the alias on the losing
    note, or rename the note that took the URL. Real example: adding a note
    `OLAP Cubes.md` collides with `OLAP.md`'s `OLAP Cubes` alias, since the new
    note now owns `/brain/olap-cubes`.
  - `config.toml` — `disableAliases = false`.
- **Tradeoff**: alias pages are meta-refresh + `<link rel="canonical">`, not
  301s. `static/.htaccess` still holds the hand-written 301s for renames where
  no alias exists. Where both cover the same URL (5 today, e.g.
  `learning-in-public`) Apache rewrites first, so the 301 wins.
- **Files**: `utils/obsidian-quartz/src/slug.rs`, `file_utils.rs`,
  `enrich_with_blog.rs`, `main.rs`, `config.toml`

### 2026-08-14: Raw Markdown output per note

Every note is now published a second time as plain Markdown at `/brain/<slug>/index.md`, matching what the blog has been doing at `/blog/<slug>/index.md`. The point is LLM and scraper access to the source text without nav, graph, backlinks and footer around it.

- **`config.toml`**: added `[mediaTypes."text/plain"]` (`suffixes = ["md"]`), `[outputFormats.MarkDown]`, and `[outputs] page = ["HTML", "MarkDown"]`. Only the `page` kind is overridden so every other kind keeps Hugo's defaults. Marked `LOCAL ADDITION` in the file, since the `Makefile` upstream-sync targets check `config.toml` out from `upstream/hugo`.
- **`layouts/_default/single.md`**: new two-line template, `# {{ .Title }}` + `{{ .RawContent }}`.
- **Output is the Obsidian source**: `.RawContent` runs before `textprocessing.html`, so wikilinks, transclusions and callouts appear in their raw form. Frontmatter is stripped, the title is re-added as an H1.
- **Verified**: 675 `.md` files, `/brain/index.xml` intact (575 KB), `sitemap.xml` still 696 URLs with 0 `.md` entries, 0 `.md` under `public/tags/`, sampled `deep-life/index.html` renders normally.
- **Not discoverable by crawl**: no sitemap entry (a second format of the same content muddies duplicate-content signals) and no `<link rel="alternate">` in the page head. The convention is documented in the blog's `static/llms.txt`.
- **Files**: `config.toml`, `layouts/_default/single.md`.

### 2026-08-11: Change-badge fixes — new notes, creation word counts, publish label

Four fixes to `utils/recent_updates.py` after new notes (e.g. *terminal multiplexer*) showed no `NEW` badge and creation rows read `· 0 words`. Root causes were independent despite surfacing together on fresh notes.

- **Uncommitted content now counts** (`worktree_word_stats`): the generator ran in `prepare` *before* the `content/` submodule was committed, so a just-added note had no git history and produced no JSON entry (no badge, no popover) until the next deploy. It now also scans the working tree — untracked notes as brand-new creations dated "now", tracked edits via `git diff HEAD` folded in as a "now" session. No forced commit; parser is shared with the git-log path.
- **Creation word counts fixed** (`seen_hunk` flag): a file-creation hunk header is `@@ -0,0 +1,N @@`, so `old_ln` stays `0` for the whole hunk and the old `if old_ln == 0: continue` preamble guard silently dropped *every* added line → creation rows read `0 words`. The guard now gates on "have we passed the first `@@` yet", counting the added body of new files. (Notes committed empty and filled later still read `0` — correct.) Cut zero-word creation rows 551 → 8.
- **Creation session exempt from the `lastmod` ceiling**: a real content commit newer than a stale `lastmod` (edit that didn't bump the date) was ceilinged away; when it had merged into the creation session, the whole note disappeared — losing its `NEW` badge *and* popover. The creation session is now always kept; live-edited notes also raise their ceiling to today. The tooling-noise ceiling is unchanged for every other session (verified: 0 post-`lastmod` non-creation rows leak).
- **`published` vs `new` label widened**: the origin row now reads `published` whenever a `createddate` exists (true creation already shown in the meta line), not only when it strictly *predates* the first commit. Same-day create-and-publish notes (155 of them) now read `published` instead of `new`. Homepage `NEW` badge is a separate axis and is unaffected.
- **Files**: `utils/recent_updates.py`.

### 2026-08-07: Change badges + per-note edit history (git word-diffs)

The recent-notes list and every note page now show *how much* a note changed, from the `content/` git history at build time. Recent-notes pills read green `NEW · 1,079w` (brand-new) or blue `UPD · ~80w` (gross words in the last edit); a note page adds a "recently updated" dot whose hover/tap popover lists up to 5 recent editing sessions with `+added / −removed` counts — no commit messages.

- **`utils/recent_updates.py`** (stdlib, ported from the newsletter generator): one `git log` scan → `data/recent_updates.json`, keyed by filename stem (== Hugo `.File.BaseFileName`), each `{status, words, sessions}`. Runs as one line in `prepare` / `prepare-python`. Tunables: `LOOKBACK_DAYS` 180, `SESSION_GAP_HOURS` 24, `MAX_SESSIONS` 5.
- **Sessions**: commits ≤ 24h apart collapse into one, so a same-afternoon burst reads as a single change. Badge size is *gross* (added + deleted); `new` vs `updated` from whether the note's first commit falls in that session.
- **Rendering**: pills in `layouts/partials/page-list.html` (shared, so they also show on tag/section/taxonomy listings); popover in `layouts/_default/single.html`, pure-CSS via `:hover` / `:focus-within`, all-`<span>` to stay valid inside `<p>`.
- **Colors** (`assets/styles/custom.scss`, Kanagawa): `--badge-new` `#76946A`, `--badge-upd` `#658594` (= dark `--secondary`), `--badge-del` `#C34043`; ASCII-only chunk top to avoid the Sass-BOM bug.
- **Newsletter footer** (`layouts/partials/newsletter-footer.html`): now takes optional `label` / `desc` (`safeHTML`), appended below the recent list via `recent.html`; default callers unchanged.
- **Files**: `utils/recent_updates.py`, `layouts/partials/page-list.html`, `layouts/_default/single.html`, `layouts/partials/recent.html`, `layouts/partials/newsletter-footer.html`, `assets/styles/custom.scss`, `Makefile`, `.gitignore`.

### 2026-08-07: Per-note change popover + edit-history refinements

Follow-up to the badges above: the "recently updated" dot on note pages got a hover/tap popover of recent editing sessions, plus several accuracy fixes so it reflects *real content* changes only.

- **Real-content-only counts**: word diffs now **exclude the frontmatter block** (line-number tracking through each hunk), so OG `description:`, `createddate:` extraction, and `lastmod:` bumps count as 0. Sessions are also **ceilinged at the note's `lastmod`** — the popover never shows a change newer than the "Last updated" line, since `lastmod` is the authoritative real-edit date (`obsidian-quartz` from vault mtime + `revert-lastmod-only.sh`). A note whose only recent git activity is tooling shows no dot.
- **Creation row**: the session containing a note's first commit renders `new · N words` (matching the badge) instead of churn — or `published · N words` when frontmatter `createddate` predates the first git commit (note written privately, published later), so it doesn't compete with the meta "Created" date. The badge picks the most recent *content* session so a trailing metadata commit never reads `0 words`.
- **Lookback 180 → 1825 (≈5y)**, `MAX_SESSIONS` 5 → 7 — shows a note's multi-year refinement history. No viewer cost (baked into HTML, popover capped at `MAX_SESSIONS` rows, bounded by `lastmod`); only the local build scan grows (~1.7s). The three tunables now live in `config.toml` `[params]` (`recentUpdates*`), read by the script via `tomllib`.
- **Popover UX** (`layouts/_default/single.html`, `assets/styles/custom.scss`): pure-CSS `:hover` / `:focus-within` on desktop; a small inline script toggles `.nc-open` for tap on touch devices (tap-outside / `Escape` to dismiss). Solid opaque surface (`--nc-bg` `#16161D` dark / `#fff` light) at `z-index:40` — fixes the theme's `article > .meta { opacity: .7 }` which made the popover translucent *and* trapped it under the article body (overridden to `opacity:1`, meta re-muted via color). `+added`/`−removed` in `--badge-new`/`--badge-del`.
- **Files**: `utils/recent_updates.py`, `layouts/_default/single.html`, `assets/styles/custom.scss`, `config.toml`.

### 2026-08-04: `lastmod` no longer bumps when a note's content is unchanged

`obsidian-quartz` sets each note's `lastmod` to `max(existing lastmod, source file mtime)`. Obsidian bumps a file's mtime on *every* save — including an accidental edit that was undone back to identical content — so a note's date would jump to today with no real change. Because `content/` is its own git submodule, a note whose only diff vs `HEAD` is the `lastmod:` line had no real change and can be restored.

- **Post-processing step** (`utils/revert-lastmod-only.sh`): runs in `prepare` right after `obsidian-quartz` regenerates `content/`. For each changed `.md`, it strips diff headers and the `lastmod:` line from `git diff -U0`; if nothing else changed, the note is restored to its committed state.
- **Self-correcting**: the next `make` bumps mtime and `lastmod` again, this step reverts it again — the date stays pinned to the committed value until a *real* content edit lands, at which point `lastmod` updates and gets committed normally.
- **Lock-free restore**: uses `git show HEAD:<path> > <path>` instead of `git checkout`, so it writes only the working-tree file and never grabs the submodule `index.lock` — avoids a `fatal: Unable to create '.git/modules/content/index.lock'` race against concurrent `lazygit` / `gitstatusd` watchers on the submodule.
- **Scope**: only acts on files git already flags as modified inside `content/`; new/untracked notes keep their fresh `lastmod`. If tool formatting ever changes globally, those notes show real-line diffs and are correctly kept.
- **Files**:
  - `utils/revert-lastmod-only.sh` — the revert step
  - `Makefile` — `bash utils/revert-lastmod-only.sh` in `prepare`, after `obsidian-quartz`

### 2026-08-04: Obsidian block & heading transclusions render inline

Obsidian embed transclusions — `![[Note#^block-id]]` (block reference) and `![[Note#Heading]]` (section reference) — used to fall through the image-embed branch and render as a broken `<img>`. They now render inline as a quoted blockquote pulled from the source note, matching how they look in Obsidian.

- **How it works** (`layouts/partials/textprocessing.html`): a new transclusion pre-pass runs *before* the wikilink loop. For each `![[...#...]]` it resolves the target via `GetPage`, reads its `RawContent`, and extracts:
  - **Block ref (`#^id`)** — the paragraph carrying that block id (the `^id` marker is stripped).
  - **Heading ref (`#Heading`)** — everything under the heading until the next same-or-higher heading (deeper subheadings are included).
  - The extracted markdown is rendered with `RenderString` and wrapped in a `<blockquote>`.
- **Nested content resolves for free**: because the pre-pass injects the embedded content *before* the wikilink/image loop computes its matches, any `[[wikilinks]]` and `![[images]]` inside the embedded block/section get resolved by the existing machinery (e.g. an image inside an embedded section becomes a real `<img>`).
- **Back-link affordance**: each embed gets a small arrow-icon link (`.transclusion-link`) floated to the top-right of the quote — the text wraps around it. It carries `data-src` so the hover popover preview works, and it jumps to the exact spot: heading refs link straight to the target's heading anchor (`/brain/<note>#<heading>`), and block refs link to the block's enclosing heading (tracked during extraction; falls back to the note top if the block sits above any heading).
- **Graceful fallback**: an unpublished target note renders as a broken-styled link; a published note whose referenced block/section isn't published renders as a plain working link to the note. The raw `#^id` is never leaked into the visible label.
- **Callout-safe**: the injected `<blockquote>` is intentionally class-less, so the existing callout normalization (which tags every bare `<blockquote>` as `callout` and walks them in order) stays aligned and treats it as an ordinary quote.
- **Block-id placement**: an `^id` marker can sit inline at the end of a block, or on its own line *below* the block (Obsidian allows both, including across a blank line). Extraction tracks the current and previous block so the standalone-below form resolves to the block above it. Fenced code blocks (e.g. Mermaid) are tracked too, so the blank lines inside a fence don't split the block — a `^id` under a diagram captures the whole diagram, not a fragment.
- **Edge cases**:
  - If the referenced block is *itself* a `> ` blockquote or a `> [!callout]`, its leading `>` and any `[!marker]` are stripped before rendering, so it shows as our single quote instead of a quote-inside-a-quote or a literal `[!important]`.
  - The embed is injected as `</p><div class="transclusion">…</div><p>` so the block-level quote becomes a proper *sibling* paragraph rather than a block nested inside a `<p>` (which the browser would auto-close, orphaning any adjacent text out of its paragraph and stripping its normal font/color/spacing). A cleanup pass after the loop drops the leftover leading/trailing `<br>` and empty `<p></p>`. Safe because no embed in the vault sits inside a list item or blockquote — every one is in paragraph context.
- **Files**:
  - `layouts/partials/textprocessing.html` — transclusion pre-pass + source link
  - `assets/styles/custom.scss` — `.transclusion` / `.transclusion-link` styles (float top-right; ASCII-only so no Sass BOM issue)

### 2026-07-31: Interactive graph shows memories (photo feed)

The local graph now surfaces a fourth node type: **memories** from the blog's photo feed at [ssp.sh/memories](https://ssp.sh/memories). When a memory caption references a brain note via `[[wikilink]]`, viewing that note shows the memory as a green node — so a note like *Travel where You Are* surfaces the photos that reference it. Extends the [2026-06-01](#2026-06-01-interactive-graph-shows-blog-posts-and-book-chapters) blog/book graph work.

- **Node type**: **Memories** (`#98bb6c` Kanagawa springGreen) — memory at `ssp.sh/memories/<slug>`. Color, legend label, and filter are driven by the `paths:` entry in `data/graphConfig.yaml`, exactly like blog/book — no per-type code in `graph.js` beyond a prefix branch.
- **Click behavior**: opens the memory in a new tab (external, like blog/book); brain nodes keep SPA navigation.
- **Data flow**: a new `obsidian-quartz enrich-with-memories` subcommand reads `../sspaeti-hugo-blog/content/memories/*/index.md` directly (no hugo-obsidian scan — the blog only indexes `content/posts`), extracts `[[wikilinks]]` (handles `[[Target|Display]]` aliases, skips `_index`, reuses `enrich_with_blog::unicode_sanitize` so slugs match hugo-obsidian), and injects memory→brain edges + `type:"memory"` nodes into `linkIndex.json` / `contentIndex.json`. Same one-directional enrich pattern as `enrich-with-blog` / `enrich-with-book`.
- **Search stays clean**: the step runs *after* `merge-search-index` in `prepare` (same trick as `enrich-with-book`), so memories live in the graph only — never in `Ctrl+K` search.
- **Additive & idempotent**: only inserts new `/memories/*` nodes/edges; existing brain/blog/book ids and edges are untouched. Wikilink targets that aren't published brain notes are silently skipped (no dangling nodes). Re-running adds 0.
- **Files**:
  - `utils/obsidian-quartz/src/enrich_with_memories.rs` — the importer (registered in `main.rs`)
  - `assets/js/graph.js` — `/memories/` click routing, legend label, filter + prefetch guards
  - `data/graphConfig.yaml` — `/memories/` node color via `paths:`
  - `Makefile` — `obsidian-quartz enrich-with-memories` at the end of `prepare` (after `merge-search-index`)

### 2026-06-28: Unified search v2 — blog + brain in one modal

A full-screen FlexSearch modal that searches blog posts (ssp.sh) and brain notes (ssp.sh/brain) together. Triggered by `Ctrl+K` or `/`. Results show source badges (blog / brain), dates, and a highlight of the matching excerpt. Blog entries float to the top; filter buttons narrow by source or date.

**Toggle**: `searchVersion` in `data/config.yaml` — `v2` = unified (default), `v1` = original brain-only FlexSearch.

**Index**: A merged `searchIndex-v2.json` is generated at build time by `obsidian-quartz merge-search-index`. It combines brain's `contentIndex.json` with the blog's `contentIndex.json`, enriching each entry with `source`, `created`, `updated` (from frontmatter `createddate:` / `lastmod:`), and `tags`. The file is written to `assets/indices/` (brain) and synced to `../sspaeti-hugo-blog/static/indices/` automatically.

**Date accuracy**: Brain note dates are read directly from frontmatter (`createddate:` / `lastmod:`) — not from file mtime, which is always today after Obsidian copies.

**Navigation**: Brain results use SPA (`Million.navigate`) with the `/brain` prefix stripped (since `BASE_URL` already includes it); blog results always use plain `href`.

**Files**:
- `assets/js/full-text-search-v2.js` — self-contained FlexSearch IIFE with shims for `removeMarkdown`/`highlight` (brain has them from `util.js`; blog does not)
- `layouts/partials/search.html` — 3-way branch: v2 → semantic → v1
- `assets/styles/base.scss` — `#search-filters`, `.source-badge`, `.result-date` styles
- `utils/obsidian-quartz/src/merge_search_index.rs` — Rust subcommand; walks `content/` for frontmatter dates
- `Makefile` — `obsidian-quartz merge-search-index` runs in both `prepare` and `prepare-python` targets

### 2026-06-24: Gallery shortcode for image folders

`{{< gallery folder="_img/todays-office/todays-office-recent" >}}` in any note renders a CSS grid of lazy-loaded thumbnails with Lightbox2 click-to-enlarge.

- **Shortcode** (`layouts/shortcodes/gallery.html`): takes a `folder` path relative to `content/` and an optional `exclude` parameter (comma-separated filenames). Uses Hugo's `readDir` to list images — no page bundle required, so it works with the brain's flat `.md` structure. Lightbox2 CSS/JS loaded from CDN once per page via `.Page.Scratch`.
- **CSS** (`assets/styles/custom.scss`): `.gallery-grid` — `auto-fill minmax(180px, 1fr)` grid, `aspect-ratio: 4/3`, `object-fit: cover`, hover scale.
- **Image folder**: `content/_img/todays-office/` with subdirs `todays-office-recent/`, `todays-office-archive/`, `todays-office-older/`, `chronology-desk/`, `micro-journal-pics/` (renamed from originals to remove spaces/apostrophes for clean URLs).
- **Compression**: `make compress-gallery` batch-resizes JPEGs in-place via ImageMagick (≤1920px, q78, strip EXIF).
- **Blog parallel**: `sspaeti-hugo-blog/layouts/shortcodes/gallery.html` does the same thing but via `.Page.Resources.ByType "image"` (page-bundle approach). The brain shortcode uses `readDir` instead since the brain doesn't use page bundles.

### 2026-06-03: Hover popover previews + scoped CORS for cross-site embedding

A fetch-based hover popover replaces the legacy `popover.js`. Hovering any internal link opens a scrollable preview of the destination note (title, meta line including reading time, full content) rendered from the actual brain HTML — no precomputed JSON index, so notes always show current content. The same JS/CSS is consumed by the [blog](https://www.ssp.sh) and the [DEDP book](https://www.dedp.online) via build-time copy, giving readers on those sites the same brain-link hover experience.

- **Popover implementation** (`assets/js/popover-v2.js`, `assets/css/popover-v2.css`):
  - Selector parametrized via `window.initPopoverV2({selector: "..."})`. Brain uses the default `a.internal-link[href]`; blog/book pass `a[href*="ssp.sh/brain"]`.
  - Branches on `Content-Type`: HTML extracts elements with class `popover-hint` (title, meta, content body — marked in `single.html` / `textprocessing.html` so site chrome, TOC, tags, footer, graph, backlinks are excluded); image responses render `<img>`; PDF responses embed `<iframe>`.
  - Anchor scroll: links to `#heading` scroll the inner div to the prefixed `#popover-internal-<heading>`.
  - Per-pathname cache; outer 1rem padding + `:hover` keeps the popover open while the cursor crosses from the link to the popover for scrolling.
  - Behind feature flag `enableLinkPreviewV2` in `data/config.yaml`. The v1 popover code path remains available for rollback.
  - Light + dark mode rules cover brain (`[saved-theme="dark"]`), blog (uBlogger `body[theme="dark"]`), and all 9 book themes (`html.ayu`, `html.burgundy`, `html.coal`, `html.kanagawa`, `html.light`, `html.navy`, `html.pinkrose`, `html.rust`, `html.tokyonight`) — book uses `var(--bg)` / `var(--fg)` / `var(--links)` / `var(--inline-code-color)` so the popover adapts to whichever theme the reader picks.
- **CORS** (`static/.htaccess`): `SetEnvIf Origin "^https://(www\.)?(ssp\.sh|dedp\.online)$"` + `Header always set Access-Control-Allow-Origin` + `Header always merge Vary "Origin"`. The `always` keyword is required so headers apply to 3xx canonical-host redirects (otherwise the browser blocks the redirect before the final 200). After deploy, the Bunny brain pull-zone cache must be purged once to evict pre-CORS entries.
- **Image wikilinks** (`layouts/partials/textprocessing.html`, `utils/obsidian-quartz/src/file_utils.rs`): `[[image.ext]]` (without `!`) now renders as a working `<a href>` (was a broken `<a>` with no href). The rust util's regex relaxed from `\[\[...\]\]` requiring `!` to `!?\[\[...\]\]`, so the asset gets copied to public output regardless of which form is used. Combined with the popover's image branch, hovering an `[[img.webp]]` link shows the image directly in the popover.
- **Reading time**: `layouts/_default/single.html` now renders `{{ .ReadingTime }} min read` in the meta line for both the page and the popover preview.
- **Files**:
  - `assets/js/popover-v2.js`, `assets/css/popover-v2.css` — canonical popover (copied verbatim to blog and book by their `sync-popover` Makefile targets, alongside `floating-ui.core.umd.min.js` and `floating-ui.dom.umd.min.js`)
  - `layouts/partials/head.html` — flag-gated v1/v2 toggle, loads CSS + JS, calls init
  - `layouts/partials/textprocessing.html`, `layouts/_default/single.html` — `popover-hint` markers on title/meta/content; non-`!` image wikilink handling; reading time in meta
  - `static/.htaccess` — scoped CORS for `(www.)?(ssp.sh|dedp.online)` with `Header always`
  - `utils/obsidian-quartz/src/file_utils.rs` — image-copy regex catches non-`!` wikilinks
  - `data/config.yaml` — `enableLinkPreviewV2: true`

### 2026-06-01: Interactive graph shows blog posts and book chapters

The local graph on every brain note now surfaces connections to two sister sites — the [blog](https://ssp.sh/blog) and the [DEDP book](https://www.dedp.online) — alongside brain↔brain wikilinks. This makes the second brain a true hub: every note shows what posts cite it and which book chapters reference it.

- **Node types** (legend shown on every local graph that has connections):
  - **Current** (rose) — the page you're on
  - **Note** (orange) — brain note linked via wikilink
  - **Blog** (`#60a5fa` blue) — blog post at `ssp.sh/blog/<slug>`
  - **Book** (`#a78bfa` purple) — DEDP book chapter at `dedp.online/<path>.html`
  - **`···` Outgoing** — dotted line marks brain→external edges (e.g., the brain note has `[text](https://ssp.sh/blog/X)`). Incoming edges from blog/book stay solid.
- **Click behavior**: blog and book nodes open in a new tab, brain nodes use the existing SPA navigation. Search (`Ctrl+K`) excludes blog and book entries — they live in the graph only.
- **Edge direction styling**: outgoing brain→external is dotted, incoming external→brain is solid, brain↔brain is solid.
- **Data flow**:
  - Blog repo's `helper-scripts/enrich-link-index.py` already populates `static/indices/linkIndex.json` with brain↔blog edges (both directions).
  - DEDP book's `utils/dedp-link-index` Rust CLI generates `linkIndex.js` (`window.DEDP_LINK_INDEX = {...}`) with chapter→brain edges (`type: "brain"`, target `brain:<slug>`).
  - Two new `obsidian-quartz` subcommands import these into the brain's indices: `enrich-with-blog` and `enrich-with-book`.
- **Frontmatter URL resolution for blog**: blog posts use `url: /blog/X` frontmatter overrides — the script parses each `index.en.md` / `index.md` and extracts the actual URL instead of guessing from the folder name.
- **Idempotency**: re-running `make prepare` adds 0 new edges if nothing has changed; nodes with the same slug as a brain note are never overwritten (`Map.entry().or_insert_with` semantics).
- **Files**:
  - `utils/obsidian-quartz/src/enrich_with_blog.rs`, `enrich_with_book.rs` — the importers
  - `assets/js/graph.js` — click routing, dasharray on outgoing edges, conditional legend
  - `assets/js/full-text-search.js` — skip `/blog/` and `/book/` keys
  - `data/graphConfig.yaml` — node colors via `paths:`
  - `Makefile` — chains `make -C ../sspaeti-hugo-blog prepare` and `make -C ../../book/dedp link-index` before each enrich step (leading `-` so a missing sister repo is non-fatal)

### 2026-05-24: Mermaid diagrams as OG images
- **Mermaid OG rendering** (`utils/obsidian-quartz/src/svg_generator.rs`, `file_utils.rs`):
  - Set `ogimage: mermaid` in note frontmatter to use the first ` ```mermaid ` block as the social-media preview image. Use `mermaid2`, `mermaid3`, … to target later blocks.
  - Pipeline: extract block → render via `mmdc` (dark theme, `#1F1F28` background matching the OG template, 3× puppeteer scale for crisp anti-aliasing) → composite onto a 1200×630 canvas with 50px padding via ImageMagick (Lanczos filter, WebP quality 92).
  - Output written to `content/_img/feature/mermaid/<slug>.webp` and the frontmatter `ogimage` value is rewritten to the resolved path so the existing `head.html` resolver works unchanged.
  - On failure (block missing, `mmdc` errors) the `ogimage` key is dropped so the title-based generator takes over as a fallback.
  - Existing-file cache: re-renders only when the target WebP doesn't already exist (delete it to force a refresh).
- **Hugo template** (`layouts/partials/head.html`):
  - Added `/mermaid/` to the `summary_large_image` Twitter-card detection (alongside the existing `/gen/` rule).
- **External dependencies**: `@mermaid-js/mermaid-cli` (`mmdc`, Node + Chromium); ImageMagick (`magick`).

### 2026-04-17: Obsidian BASE file support for database views
- **BASE File Publishing** (`utils/obsidian-quartz/src/base_*.rs`):
  - Added support for Obsidian Database Folder plugin `.base` files
  - Parses BASE YAML files with filters, views, properties, and formulas
  - Implements temporary staging workflow to avoid private vault scanning:
    - Copies source files to `/content/BASES/<base-name>/` during processing
    - Queries from staging folder to build tables
    - Cleans up staging folder after generation
  - **Filter Support**:
    - Folder filters: `file.path.contains("path")`
    - Extension filters: `file.ext.contains("md")`
    - Exclusion patterns: `!file.path.contains("path")` to skip folders
    - Recursive subdirectory scanning
  - **Table Generation**:
    - Renders HTML tables with proper styling (`base-table-container`, `base-table`)
    - Generates wikilinks (`[[Name]]`) that resolve to published content
    - Supports multiple columns with custom properties
    - Includes description/intro content before tables
  - **Frontmatter**:
    - Sets `enableToc: false`, `enableBacklinks: false`, `enableGraph: false`
    - Auto-generates title from BASE filename
  - **Examples**: Coffee Beans (46 entries), Books (184 entries, excluding 1256 Study books)
- **Code Structure**:
  - `base_parser.rs`: Parse BASE YAML into Rust structs (serde)
  - `base_query.rs`: Query notes with filter expressions, extract folder/extension/exclusion patterns
  - `base_renderer.rs`: Render notes as HTML tables with formatted values (ratings, prices)
  - `file_utils.rs`: Orchestrate BASE processing workflow with staging and cleanup

### 2026-04-17: Smart description extraction and OG image enhancement
- **Description Extraction** (`utils/obsidian-quartz/src/file_utils.rs`):
  - Automatically extracts clean descriptions from first paragraph after frontmatter
  - Removes wikilinks (`[[Link]]` → `Link`), markdown links (`[Text](URL)` → `Text`)
  - Strips formatting, list markers, blockquotes
  - Smart sentence truncation (prefers complete sentences, max 180 chars)
  - Stores as quoted `description: "..."` in frontmatter for proper YAML syntax
  - Manual override via `desc:` frontmatter field
- **OG Image Enhancement** (`utils/obsidian-quartz/src/svg_generator.rs`):
  - Added description text overlay (24px, Kanagawa oldWhite #C8C093)
  - Reduced title font sizes (44-60px) to make room for description
  - Optimized text wrapping (title: 25 chars/line, description: 60 chars/line)
  - Removed fixed accent line for cleaner layout
- **Hugo Template Updates** (`layouts/partials/head.html`):
  - Created `$cleanDescription` variable with priority: manual → auto-extracted → .Summary
  - Applied wikilink/markdown cleaning to all meta tags
  - Updated og:description, twitter:description, and JSON-LD schema

### 2025-10-16: Fix cross-section navigation (brain ↔ blog)
- Modified [`assets/js/router.js`](assets/js/router.js) to intercept clicks between `/brain/` and other sections, forcing full page loads instead of SPA navigation
- Prevents "null" page errors when navigating from brain to main blog
- Compatible with [`assets/js/external-links.js`](assets/js/external-links.js) which handles truly external links

