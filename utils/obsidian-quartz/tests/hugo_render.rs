//! Regression tests for the Hugo template `layouts/partials/textprocessing.html`
//! (embeds/transclusions, wikilinks, blockquotes and callouts).
//!
//! The template can only be exercised by Hugo itself, so this test builds the
//! fixture notes in `tests/hugo-render/content` with the site's real layouts
//! (`config.toml` + `tests/hugo-render/config.toml`, which only swaps the content
//! mount) and asserts on the generated HTML.
//!
//!     cargo test --test hugo_render        # or `make test` in the repo root
//!
//! When an embed/callout/wikilink rendering bug is fixed, add a fixture line and
//! an assertion here so it cannot silently come back.

use regex::Regex;
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use std::process::Command;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").canonicalize().unwrap()
}

fn build() -> PathBuf {
    build_with(&[])
}

/// Build with extra config files layered after the fixture config (`--config a,b,c`).
fn build_with(extra: &[&str]) -> PathBuf {
    let root = repo_root();
    // Hugo silently builds the real content/ if the fixture mount is missing.
    assert!(
        root.join("utils/obsidian-quartz/tests/hugo-render/content/embedder.md").is_file(),
        "fixture notes missing under tests/hugo-render/content"
    );
    let out = std::env::temp_dir().join(format!("brain-hugo-render-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let mut configs = vec!["config.toml", "utils/obsidian-quartz/tests/hugo-render/config.toml"];
    configs.extend_from_slice(extra);
    let status = Command::new("hugo")
        .current_dir(&root)
        .args(["--quiet", "--config", &configs.join(","), "-d"])
        .arg(&out)
        .status()
        .expect("hugo must be installed and on PATH");
    assert!(status.success(), "hugo build of the test fixtures failed");
    out
}

/// The note body as textprocessing.html emitted it (`<div class="e-content">` up
/// to the newsletter footer that single.html appends after it).
fn content(out: &Path, slug: &str) -> String {
    let html = std::fs::read_to_string(out.join(slug).join("index.html")).unwrap();
    let start = html.find(r#"<div class="e-content popover-hint">"#).expect("e-content div");
    let end = html[start..].find(r#"<div class="nl-footer">"#).expect("nl-footer div") + start;
    html[start..end].to_string()
}

/// The `<div class="transclusion">` that directly follows the paragraph `label`.
fn transclusion_for(html: &str, label: &str) -> Option<String> {
    let re = Regex::new(&format!(
        r#"(?s){}</p><div class="transclusion">(.*?)</blockquote></div>"#,
        regex::escape(label)
    ))
    .unwrap();
    re.captures(html).map(|c| c[1].to_string())
}

fn heading_ids(html: &str) -> HashSet<String> {
    Regex::new(r#"<h[1-6] id="([^"]+)""#)
        .unwrap()
        .captures_iter(html)
        .map(|c| c[1].to_string())
        .collect()
}

/// The `#anchor` of the `<a href="/brain/source-note/#...">` whose text is `text`.
fn anchor_of_link(html: &str, text: &str) -> Option<String> {
    Regex::new(&format!(r#"<a href="/brain/source-note/#([^"]+)"[^>]*>{}</a>"#, regex::escape(text)))
        .unwrap()
        .captures(html)
        .map(|c| c[1].to_string())
}

fn is_match(html: &str, re: &str) -> bool {
    Regex::new(re).unwrap().is_match(html)
}

#[test]
fn textprocessing_renders_embeds_wikilinks_and_callouts() {
    let out = build();
    let page = content(&out, "embedder");
    let source = content(&out, "source-note");
    let source_ids = heading_ids(&source);

    // --- heading embeds ---------------------------------------------------
    let t = transclusion_for(&page, "Heading embed, plain:").expect("plain heading embed renders the section");
    assert!(t.contains("Plain section body."), "plain heading embed body");
    assert!(t.contains(r#"href="/brain/source-note/#plain-heading""#), "plain heading embed links to the heading anchor");

    // Apostrophes: goldmark's typographer turns ' into &rsquo; in the rendered
    // HTML the template reads, which used to make the heading lookup fail and
    // the embed collapse to a bare link (![[AI Writing#There's no way ...]]).
    let t = transclusion_for(&page, "Heading embed with comma and apostrophe:")
        .expect("heading with comma + apostrophe embeds the section (not a bare link)");
    assert!(t.contains("Apostrophe section body"), "apostrophe heading embed body");
    let anchor = Regex::new(r#"href="/brain/source-note/#([^"]+)""#).unwrap().captures(&t).map(|c| c[1].to_string());
    assert!(
        anchor.as_deref().map_or(false, |a| source_ids.contains(a)),
        "apostrophe heading embed anchor must be a real heading id, got {:?} (ids: {:?})",
        anchor, source_ids
    );

    // Obsidian drops :, #, |, ^, [ and ] when it writes a heading link, so the
    // embed text never equals the heading text. Hugo's heading id (anchorize)
    // drops that punctuation too, so the section is matched by id, not by text:
    // ![[Convert Markdown ... #Paste from Markdown Google Docs]] used to collapse
    // to a bare link because the heading reads "Paste from Markdown: Google Docs".
    for (label, body, id, what) in [
        ("Heading embed written the way Obsidian links it (colon dropped):", "Punctuated section body.", "punctuated-heading-with-parens--ampersand", "colon dropped"),
        ("Heading embed with hash and wikilink stripped:", "Hash and wikilink heading body.", "tags-like-publish-and-wikilink-in-a-heading", "# and [[ ]] stripped"),
        ("Heading embed with question mark, quotes and slash:", "Question mark heading body.", "whats-the-plangoal", "?, quotes and / kept"),
    ] {
        let t = transclusion_for(&page, label).unwrap_or_else(|| panic!("heading embed ({what}) renders the section, not a bare link"));
        assert!(t.contains(body), "heading embed ({what}) body");
        assert!(source_ids.contains(id), "fixture heading id {id} exists (ids: {:?})", source_ids);
        assert!(t.contains(&format!(r#"href="/brain/source-note/#{id}""#)), "heading embed ({what}) links to the heading anchor:\n{t}");
    }

    let t = transclusion_for(&page, "Heading embed whose section is a callout:").expect("callout section embed renders");
    assert!(t.contains("Callout body text inside the source note."), "callout section embed body");
    assert!(!t.contains("[!note]"), "embedded callout: no literal [!note]");
    assert_eq!(t.matches("<blockquote").count(), 1, "embedded callout: no nested blockquote");

    // --- block + whole-note embeds ---------------------------------------
    let t = transclusion_for(&page, "Block embed:").expect("block reference embeds its paragraph");
    assert!(t.contains("Block paragraph text with a block id."), "block embed body");
    assert!(!t.contains("^blk123"), "block id is stripped from the embed");
    assert!(t.contains(r#"href="/brain/source-note/#last-heading""#), "block embed links to its enclosing heading");

    // A quote/callout opening directly under a text line (no blank line) is its
    // own block: the embed must show only the quote, not the intro line above it
    // (![[Will AI replace Humans#^465c0c]] used to pull in "Updated opinion ...:").
    for (label, body, intro, id) in [
        ("Quote block embed, id at end:", "Quote one body", "Intro line glued to quote one", "qte111"),
        ("Quote block embed, id after blank:", "Quote two body", "Intro line glued to quote two", "qte222"),
        ("Quote block embed, id on next line:", "Quote three body", "Intro line glued to quote three", "qte333"),
        ("Quote block embed, already spaced:", "Quote four body", "Intro line spaced from quote four", "qte444"),
        ("Callout block embed, glued intro:", "Callout five body.", "Intro line glued to callout five", "qte555"),
    ] {
        let t = transclusion_for(&page, label).unwrap_or_else(|| panic!("{label} renders a transclusion"));
        assert!(t.contains(body), "{label}: quote body embedded:\n{t}");
        assert!(!t.contains(intro), "{label}: intro line above the quote must not be embedded:\n{t}");
        assert!(!t.contains(&format!("^{id}")), "{label}: block id stripped");
        assert!(!t.contains("[!quote]"), "{label}: no literal callout marker");
        assert_eq!(t.matches("<blockquote").count(), 1, "{label}: no nested blockquote");
        assert!(t.contains(r#"href="/brain/source-note/#quote-blocks""#), "{label}: links to its enclosing heading");
    }

    // The source note itself hides its block ids too (they used to render as a
    // stray " ^d9e52b" on /brain/audiobooks/); the embeds above still resolve
    // because they read the source's RawContent.
    for id in ["qte111", "qte222", "qte333", "qte444", "qte555", "blk123", "brk111"] {
        assert!(!source.contains(&format!("^{id}")), "source note hides block id ^{id}");
    }
    assert!(source.contains("Quote one body with the id at its end.</p>"), "text before a stripped id is kept");
    assert!(!source.contains("<p></p>"), "an id on its own line leaves no empty paragraph");

    let t = transclusion_for(&page, "Whole note embed:").expect("whole-note embed renders the note");
    assert!(t.contains("Intro paragraph of the source note."), "whole-note embed body");
    assert!(!t.contains("Origin:") && !t.contains("Somewhere Else"), "whole-note embed drops the Origin footer");
    assert!(!t.contains("[!note]"), "whole-note embed flattens callouts");

    // --- wikilinks ----------------------------------------------------------
    assert!(
        is_match(&page, r#"<a href="/brain/dont-stop/"[^>]*>Don&rsquo;t Stop</a>"#),
        "wikilink to a note with an apostrophe in its title resolves"
    );
    assert!(
        is_match(&page, r#"<a href="/brain/dash-note/"[^>]*>Dash (–|&ndash;) Note</a>"#),
        "wikilink to a note whose file name has a real en dash resolves"
    );
    for (text, what) in [
        ("apostrophe heading", "apostrophe heading"),
        ("punctuated heading", "heading with colon/parens/&"),
        ("code heading", "heading with inline `code`"),
        ("colonless heading", "heading linked without its colon"),
        ("hash heading", "heading linked without its # and [[ ]]"),
        ("question heading", "heading with ?, quotes and /"),
    ] {
        let a = anchor_of_link(&page, text);
        assert!(
            a.as_deref().map_or(false, |a| source_ids.contains(a)),
            "wikilink anchor to {} must be a real heading id, got {:?} (ids: {:?})",
            what, a, source_ids
        );
    }
    assert_eq!(anchor_of_link(&page, "block link").as_deref(), Some("blk123"), "block-id wikilink keeps its #blockid anchor");
    assert!(page.contains("<code>[[Not A Link]]</code>"), "wikilink inside inline code stays literal");
    assert!(
        page.contains(r#"<img src="/brain/pixel.png""#) && page.contains(r#"width="300""#),
        "image embed with width renders an <img>"
    );
    // expand button: lightbox.js adds it to every [data-expandable]; the image
    // wrapper carries the original file so the overlay shows it full size
    assert!(
        is_match(&page, r#"<span class="img-expandable" data-expandable data-full="/brain/pixel.png"><img src="/brain/pixel.png"[^>]*width="300"[^>]*></span>"#),
        "image embed is wrapped in the expandable span with data-full"
    );
    assert_eq!(page.matches("img-expandable").count(), 1, "a |40 icon-sized embed gets no expand wrapper");
    assert!(page.contains(r#"width="40""#), "icon-sized embed still renders");

    assert!(
        is_match(&page, r#"private host\s+<a class="internal-link broken private" title="Private link">hidden tool</a> after"#),
        "a stripped private link renders without href"
    );

    // --- blockquotes and callouts ------------------------------------------
    assert!(page.contains("<blockquote>\n<p>A plain blockquote, no callout.</p>"), "plain blockquote stays a plain <blockquote>");
    assert!(page.contains(r#"<blockquote class="note-callout">"#), "[!note] becomes a note-callout");
    assert!(
        page.contains(r#"<blockquote class="callout-collapsible callout-collapsed warning-callout">"#),
        "[!warning]- becomes a collapsed collapsible callout"
    );
    assert!(page.contains(r#"<blockquote class="callout-collapsible tip-callout">"#), "[!tip]+ becomes an expanded collapsible callout");
    assert!(!page.contains("[!"), "no literal [!type] markers survive");
    assert!(!page.contains("blockquote class=callout"), "no temporary class=callout marker survives");
    assert_eq!(page.matches("<blockquote").count(), page.matches("</blockquote>").count(), "blockquote tags are balanced");

    let _ = std::fs::remove_dir_all(&out);
}

/// The whole generated page for a slug (the meta line sits outside e-content).
fn page(out: &Path, slug: &str) -> String {
    std::fs::read_to_string(out.join(slug).join("index.html")).unwrap()
}

#[test]
fn note_status_word_and_merged_popover() {
    let out = build();

    // git-classified note: level word at the END of the meta line, popover
    // with the status section first and the sessions list under it.
    let p = page(&out, "status-note");
    let meta_start = p.find(r#"<p class="meta popover-hint">"#).expect("meta line");
    let meta = &p[meta_start..p[meta_start..].find("</p>").unwrap() + meta_start];
    assert!(meta.contains(r#"<span class="nc-label">growing</span>"#), "level word is the trigger label:\n{meta}");
    assert!(!meta.contains("recently updated"), "the old label is gone");
    let label = meta.find(r#"<span class="nc-label">growing</span>"#).unwrap();
    assert!(label > meta.find("min read").expect("min read"), "level word comes after min read");
    assert!(meta.contains(r#"<span class="nc-title">Note status</span>"#));
    assert!(meta.contains("<strong>Growing.</strong> Worked on quite a bit, still rough. Expect bullets, gaps and views that update."));
    assert!(meta.contains("Estimated from edit history · 2 sessions over 3 days · 95 words"));
    assert!(meta.contains(r#"href="/brain/taxonomy-of-note-types/""#), "link to the taxonomy note");
    assert!(meta.contains("How my notes grow"));
    let status_pos = meta.find("Note status").unwrap();
    let changes_pos = meta.find(r#"<span class="nc-title">Recent changes</span>"#).expect("sessions section");
    assert!(status_pos < changes_pos, "status section above recent changes");
    assert!(meta.contains(r#"<span class="nc-add">+12</span>"#), "session rows still render");
    assert!(meta.contains("published"), "creation row still renders");

    // manual note without sessions: status section only
    let p = page(&out, "manual-note");
    assert!(p.contains(r#"<span class="nc-label">evergreen</span>"#));
    assert!(p.contains("<strong>Evergreen.</strong> Own words, refined over time. Still grows."));
    assert!(p.contains("Set by author"));
    assert!(!p.contains("Recent changes"), "no sessions, no recent-changes section");

    // note absent from note_status.json: no trigger at all
    let p = page(&out, "embedder");
    assert!(!p.contains(r#"class="note-changes""#), "no status entry, no trigger");

    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn diagram_renderer_pele_by_config() {
    let out = build(); // production config.toml selects pele
    let page = page(&out, "diagram");
    assert!(page.contains(r#"<pre class="mermaid">"#), "fence still renders the renderer-agnostic pre.mermaid");
    // the fence text must be literal text: a real <br> element inside the <pre> is dropped
    // by el.textContent and the label's line break never reaches the renderer
    assert!(page.contains("Mermaid text&lt;br/&gt;second line"), "fence source is HTML-escaped (no live <br> element)");
    assert!(!page.contains("Mermaid text<br/>second line"), "no raw <br/> element inside pre.mermaid");
    assert!(page.contains("cdn.jsdelivr.net/npm/pele@1/dist/pele.js"), "pele ESM loader emitted");
    assert!(!page.contains("mermaid.esm.min.mjs"), "mermaid.js loader not emitted when pele is chosen");
    assert!(page.contains("window.initMermaid"), "SPA render() hook exists under pele");
    assert!(page.contains("window.__rerenderDiagrams"), "lightbox re-mount hook exists under pele");
    assert!(page.contains("useWidth"), "gantt charts are told to fill the container (pele draws them at a fixed 800px otherwise)");
    // Kanagawa theme for pele (assets/styles/pele.scss, auto-bundled into styles.css)
    let css_file = Regex::new(r#"href="[^"]*/(styles\.[a-f0-9]+\.min\.css)""#).unwrap()
        .captures(&page).expect("bundled stylesheet link")[1].to_string();
    let css = std::fs::read_to_string(out.join(css_file)).unwrap();
    assert!(css.contains("--pele-fg:"), "pele variables bundled");
    assert!(is_match(&css, r#":root[^{]*\{[^}]*--pele-bg:var\(--light\)"#), "pele background follows the site card token");
    assert!(is_match(&css, r#"(?i)\[saved-theme=dark\][^{]*\{[^}]*--pele-surface:#2a2a37"#), "dark node surface for pele (blog table surface)");
    assert!(is_match(&css, r#":root[^{]*\{[^}]*--pele-font:var\(--font-body\)"#), "pele labels use the body font");
    assert!(is_match(&css, r#"svg\.pele[^{]*\{[^}]*margin-inline:auto"#), "diagrams narrower than the card are centered");
    assert!(css.contains(".pele-cluster.platinum") && css.contains(".pele-node.engBehavior"), "classDef classes get theme-aware tints (diagram-classes.scss)");
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn diagram_renderer_mermaid_fallback() {
    let out = build_with(&["utils/obsidian-quartz/tests/hugo-render/config-mermaid.toml"]);
    let page = page(&out, "diagram");
    assert!(page.contains("mermaid@11/dist/mermaid.esm.min.mjs"), "mermaid.js loader emitted when mermaidRenderer = mermaid");
    assert!(!page.contains("npm/pele@1"), "pele not emitted when mermaidRenderer = mermaid");
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn diagram_renderer_empty_value_falls_back_to_mermaid() {
    let out = build_with(&["utils/obsidian-quartz/tests/hugo-render/config-mermaid-empty.toml"]);
    let page = page(&out, "diagram");
    assert!(page.contains("mermaid@11/dist/mermaid.esm.min.mjs"), "empty mermaidRenderer behaves like absent: mermaid.js");
    assert!(!page.contains("npm/pele@1"), "pele not emitted for an empty mermaidRenderer");
    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn note_category_link_index_and_term_page() {
    let out = build();

    // note page: "Category: <name>" sits inside the note's own Origin/References
    // paragraph (between the two lines), as plain body text; nothing in the meta line,
    // no "More" list (backlinks, links and the graph already cover that)
    let p = page(&out, "status-note");
    let meta_start = p.find(r#"<p class="meta popover-hint">"#).expect("meta line");
    let meta = &p[meta_start..p[meta_start..].find("</p>").unwrap() + meta_start];
    assert!(!meta.contains("note-category"), "meta line stays compact:\n{meta}");
    let origin = p.find("<p>Origin:").expect("origin paragraph");
    let para = &p[origin..p[origin..].find("</p>").unwrap() + origin];
    let cat = para.find(r#"<span class="note-category-line">Category: <a href="/brain/categories/data-lakes/" class="internal-link">Data lakes</a></span>"#).expect(&format!("category line inside the origin paragraph:\n{para}"));
    let refs = para.find("References:").expect("references line");
    assert!(cat < refs, "category between Origin and References:\n{para}");
    assert!(!p.contains("more-in-category"), "no More list");
    assert!(!p.contains("note-category-footer"), "no separate footer paragraph when Origin exists");

    // Origin line without References: appended to the Origin line
    let p = page(&out, "embedder");
    let origin = p.find("<p>Origin:").expect("origin paragraph");
    let para = &p[origin..p[origin..].find("</p>").unwrap() + origin];
    assert!(para.ends_with(r#"<br>
<span class="note-category-line">Category: <a href="/brain/categories/data-lakes/" class="internal-link">Data lakes</a></span>"#), "appended after Origin:\n{para}");

    // note without an Origin/References footer: own paragraph after the body
    let p = page(&out, "dont-stop");
    let fs = p.find(r#"<p class="note-category-footer"><span class="note-category-line">Category: <a href="/brain/categories/writing/" class="internal-link">Writing</a></span></p>"#).expect("footer paragraph");
    assert!(fs > p.find("e-content").unwrap() && fs < p.find("nl-footer").unwrap());

    // other: shows the word, no "More in"
    let p = page(&out, "manual-note");
    assert!(p.contains(r#"href="/brain/categories/other/" class="internal-link">Other</a>"#), "other is a real category");

    // index: curated order, descriptions, start-with hubs, counts, Other last, no tags listing
    let idx = std::fs::read_to_string(out.join("categories/index.html")).expect("categories index");
    assert!(!idx.contains("All posts"), "tags taxonomy template must not render here");
    let lakes = idx.find(r#"href="/brain/categories/data-lakes/""#).expect("data-lakes entry");
    let writing = idx.find(r#"href="/brain/categories/writing/""#).expect("writing entry");
    let other = idx.find(r#"href="/brain/categories/other/""#).expect("other entry");
    let moc = idx.find(r#"href="/brain/categories/moc/""#).expect("implicit (vault-tagged) category listed");
    assert!(lakes < writing && writing < moc && moc < other, "curated order, then vault-only categories, then Other");
    assert!(idx.contains("Lakes and table formats."), "description");
    assert!(idx.contains(r#"<span class="cat-count">1 note</span>"#), "singular count");
    let grp = idx.find("Data engineering").expect("group heading");
    assert!(grp < lakes, "group heading before its first category");
    assert!(idx.contains(r#"<a href="/brain/status-note/" class="internal-link">Status Note</a>"#), "start-with hub link");
    assert!(idx.contains(r#"<a href="/brain/hub-x/" class="internal-link">Hub (X)</a>"#), "parenthesised hub resolves:\n{idx}");
    assert!(idx.contains(r#"<span class="cat-count">3 notes</span>"#), "count for data-lakes incl. hub (x):\n{idx}");

    // term page: hubs first, then the rest by degree, description shown
    let term = std::fs::read_to_string(out.join("categories/data-lakes/index.html")).expect("term page");
    assert!(term.contains("<h1>Data lakes</h1>"), "{term}");
    let moc_term = std::fs::read_to_string(out.join("categories/moc/index.html")).expect("moc term page");
    assert!(moc_term.contains("<h1>Moc</h1>"), "implicit category gets a humanised title:\n{moc_term}");
    assert!(term.contains("Lakes and table formats."));
    let hub = term.find("Start here").expect("start here section");
    // page-list.html writes absolute permalinks, so match on the path suffix
    let s = term.find(r#"/brain/status-note/""#).expect("hub row");
    let e = term.find(r#"/brain/embedder/""#).expect("member row");
    assert!(hub < s && s < e, "hub listed before the other notes");
    assert!(!term.contains("Tag:"), "not the tags term template");

    // home feed unchanged: no category pages in the RSS
    let rss = std::fs::read_to_string(out.join("index.xml")).unwrap();
    assert!(!rss.contains("/categories/"), "RSS must not list category pages");

    let _ = std::fs::remove_dir_all(&out);
}

#[test]
fn hackernews_visible_false_hides_the_badge_but_keeps_the_front_matter() {
    let out = build();
    let shown = page(&out, "hn-shown");
    assert!(shown.contains(r#"class="hn-badge""#), "default: badge rendered");
    assert!(shown.contains("article-hackernews-banner"), "default: the note's own banner div stays");
    let hidden = page(&out, "hn-hidden");
    assert!(!hidden.contains("hn-badge"), "hackernews_visible: false hides the badge:\n{hidden}");
    // the fixture has no `description:`, so the <meta> summary still quotes the raw source; check the body
    let body = &hidden[hidden.find("e-content").unwrap()..hidden.find("nl-footer").unwrap()];
    assert!(!body.contains("article-hackernews-banner"), "...and strips the banner div from the body:\n{body}");
    assert!(body.contains("Was on HN, badge hidden."), "body text itself untouched");
    let _ = std::fs::remove_dir_all(&out);
}

/// `![](url)` of an X/Bluesky post (Obsidian's embed syntax) must render exactly
/// what the `x`/`bluesky` shortcodes render. Comparing the two, and wrapping the
/// offline/deleted-post fallback in the same div, keeps this independent of the
/// network.
#[test]
fn social_post_image_syntax_embeds_like_the_shortcodes() {
    let out = build();
    let html = content(&out, "social-embeds");
    // Everything between two label paragraphs, minus the <p> goldmark puts around images.
    let section = |from: &str, to: &str| -> String {
        let start = html.find(&format!("<p>{from}</p>")).unwrap_or_else(|| panic!("label {from}")) + from.len() + 7;
        let end = html[start..].find(&format!("<p>{to}</p>")).unwrap_or_else(|| panic!("label {to}")) + start;
        let s = html[start..end].trim();
        s.strip_prefix("<p>").and_then(|s| s.strip_suffix("</p>")).unwrap_or(s).trim().to_string()
    };

    let x = section("X shortcode:", "X image syntax:");
    assert!(x.contains(r#"<div class="x-embed-wrapper""#), "x shortcode embeds:\n{x}");
    assert_eq!(section("X image syntax:", "Twitter image syntax with query:"), x);
    assert_eq!(section("Twitter image syntax with query:", "Bluesky shortcode:"), x);

    let b = section("Bluesky shortcode:", "Bluesky shortcode, two arguments:");
    assert!(b.contains(r#"<div class="bluesky-embed-wrapper""#), "bluesky shortcode embeds:\n{b}");
    assert_eq!(section("Bluesky shortcode, two arguments:", "Bluesky image syntax:"), b);
    assert_eq!(section("Bluesky image syntax:", "Missing X post:"), b);

    // A deleted post (or no network) leaves a link, not a broken image or a failed build.
    for (from, to, url) in [
        ("Missing X post:", "Missing Bluesky post:", "https://x.com/sspaeti/status/1"),
        ("Missing Bluesky post:", "YouTube:", "https://bsky.app/profile/ssp.sh/post/doesnotexist"),
    ] {
        let s = section(from, to);
        assert!(s.contains(&format!(r#"<a href="{url}""#)) && !s.contains("<img"), "{from} falls back to a link:\n{s}");
    }

    // Unchanged: YouTube player, normal links, ordinary remote images.
    assert!(section("YouTube:", "Plain links:").contains("https://www.youtube.com/embed/8aKkldYLWV8?start=269"));
    assert!(!section("Plain links:", "Remote image:").contains("embed-wrapper"), "plain links stay links");
    assert!(section("Remote image:", "Done:").contains("<img src=\"https://example.com/x.com/status/pic.png\""));
}
