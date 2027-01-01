.DEFAULT_GOAL := serve

help: ## Show all Makefile targets
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) | awk 'BEGIN {FS = ":.*?## "}; {printf "\033[36m%-30s\033[0m %s\n", $$1, $$2}'

.PHONY: install
install: ## Install prerequisites (hugo, dart-sass, imagemagick, librsvg, rsync) and local CLI tools
	@mkdir -p $(HOME)/.local/bin $(HOME)/go/bin
	@if command -v pacman >/dev/null 2>&1; then \
		sudo pacman -S --needed hugo dart-sass imagemagick librsvg rsync; \
	elif command -v brew >/dev/null 2>&1; then \
		brew install hugo sass/sass/sass imagemagick librsvg rsync; \
	else \
		echo "Install manually: hugo, dart-sass (sass), imagemagick, librsvg (rsvg-convert), rsync"; exit 1; \
	fi
	$(MAKE) -C utils/obsidian-quartz build
	$(MAKE) -C utils/hugo-obsidian install-prod
	@for cmd in hugo sass node python magick rsvg-convert rsync obsidian-quartz hugo-obsidian; do \
		command -v $$cmd >/dev/null 2>&1 || { echo "MISSING: $$cmd"; exit 1; }; \
	done
	@echo "All prerequisites installed:"
	@hugo version
	@sass --version

update: ## Update Quartz to the latest version on Github
	go install github.com/jackyzha0/hugo-obsidian@latest
	@git remote show upstream || (echo "remote 'upstream' not present, setting 'upstream'" && git remote add upstream https://github.com/jackyzha0/quartz.git)
	git fetch upstream
	git log --oneline --decorate --graph ..upstream/hugo
	git checkout -p upstream/hugo -- layouts .github Makefile assets/js assets/styles/base.scss assets/styles/darkmode.scss config.toml data

update-force: ## Forcefully pull all changes and don't ask to patch
	go install github.com/jackyzha0/hugo-obsidian@latest
	@git remote show upstream || (echo "remote 'upstream' not present, setting 'upstream'" && git remote add upstream https://github.com/jackyzha0/quartz.git)
	git fetch upstream
	git checkout upstream/hugo -- layouts .github Makefile assets/js assets/styles/base.scss assets/styles/darkmode.scss config.toml data

# `rm -rf public` fails with "Directory not empty" when a hugo build from an
# interrupted make is still writing into public/ while rm deletes it (e.g. Ctrl-C
# in the middle of `make deploy`, then `make deploy-preview` from the blog). Kill
# any hugo whose cwd is this repo, retry the delete, and if it still won't go,
# warn and continue: hugo-generate rebuilds public/ anyway.
clean-public: ## remove public/ even if a stale hugo is still writing into it
	@for p in $$(pgrep -x hugo 2>/dev/null); do \
		if [ "$$(readlink /proc/$$p/cwd 2>/dev/null)" = "$(CURDIR)" ]; then \
			echo "killing stale hugo (pid $$p) still writing into public/"; kill $$p; \
		fi; \
	done
	@for i in 1 2 3 4 5; do \
		rm -rf public 2>/dev/null && break; \
		echo "public/ busy, retrying ($$i/5)..."; sleep 1; \
	done; \
	if [ -e public ]; then \
		echo "WARNING: could not remove public/, continuing (hugo-generate overwrites it). Still held by:"; \
		fuser -v public 2>&1 || true; \
		rm -rf public 2>/dev/null || true; \
	fi

prepare-python: ## prepare commands
	find /home/sspaeti/git/sspaeti.com/second-brain-public/content -type f -not -name ".git" -not -path "*/_img/*" -delete
	python utils/find-publish-notes.py #copy all notes from my secondbrain with hashtag #publish to quartz
	python utils/recent_updates.py #per-note change badges (new/updated + words) -> data/recent_updates.json
	$(MAKE) clean-public
	hugo-obsidian -input=content -output=/home/sspaeti/git/sspaeti.com/second-brain-public/assets/indices -index=true -root=.
	python utils/lower_case.py #change linkIndex to lowercase for proper linking
	-$(MAKE) -C ../sspaeti-hugo-blog prepare #refresh blog indices so cross-edges are current
	obsidian-quartz enrich-with-blog #merge blog<->brain cross-edges into brain indices
	obsidian-quartz merge-search-index #build merged v2 search index, copy into blog
	-$(MAKE) -C ../../book/dedp link-index #refresh book linkIndex.js so book->brain edges are current
	obsidian-quartz enrich-with-book #merge book->brain incoming edges into brain indices

# run with Rust: build with `cargo build --release`
prepare: ## prepare commands
	find /home/sspaeti/git/sspaeti.com/second-brain-public/content -type f -not -name ".git" -not -path "*/_img/*" -delete
	obsidian-quartz #copy all notes from my secondbrain with hashtag #publish to /content
	obsidian-quartz note-category #one category per note from the link graph + data/categories.yaml -> data/note_category.json, categories: front matter (+ note_category_report.md for the author); before revert-lastmod-only so a category-only change is not an update
	bash utils/revert-lastmod-only.sh #undo lastmod bump when a note's content is unchanged (only lastmod line differs)
	python utils/recent_updates.py #per-note change badges (new/updated + words) -> data/recent_updates.json
	obsidian-quartz note-status #per-note level started/growing/evergreen -> data/note_status.json (+ note_status_report.md for the author)
	cp static/second-brain.jpeg static/feature #the one in feature is used for _index note
	$(MAKE) clean-public
	hugo-obsidian -input=content -output=/home/sspaeti/git/sspaeti.com/second-brain-public/assets/indices -index=true -root=.
	# obsidian-quartz convert_to_lower_case #change linkIndex to lowercase for proper linking
	python utils/lower_case.py #change linkIndex to lowercase for proper linking
	-$(MAKE) -C ../sspaeti-hugo-blog prepare #refresh blog indices so cross-edges are current
	obsidian-quartz enrich-with-blog #merge blog<->brain cross-edges into brain indices
	obsidian-quartz merge-search-index #build merged v2 search index, copy into blog
	-$(MAKE) -C ../../book/dedp link-index #refresh book linkIndex.js so book->brain edges are current
	obsidian-quartz enrich-with-book #merge book->brain incoming edges into brain indices
	obsidian-quartz enrich-with-memories #merge memory->brain edges into brain indices (graph only, after search merge)

bsky-index: ## refresh page -> announcing bluesky post map (~10s of API calls; deploy-only, local serve reuses the committed data/bsky_posts.json)
	python utils/bsky_index.py #-> data/bsky_posts.json; leaves the existing file alone if the API is unreachable

test: ## render the fixture notes in utils/obsidian-quartz/tests/hugo-render with the real layouts and assert on the HTML (embeds, wikilinks, callouts); plus the obsidian-quartz unit tests
	python -m unittest utils/test_recent_updates.py utils/test_revert_lastmod_only.py
	cd utils/obsidian-quartz && cargo test

og-mermaid-regen: ## redraw the mermaid OG images (ogimage: mermaid) with pele; `make prepare` afterwards regenerates them
	rm -f content/_img/feature/mermaid/*.webp
	@echo "removed; run 'make prepare' (or obsidian-quartz) to regenerate with pele"

update-pele-og: ## refresh the vendored pele used for mermaid OG images (utils/pele-og/vendor) to the newest 1.x
	@tmp=$$(mktemp -d) && cd $$tmp && npm init -y >/dev/null && npm i --silent pele@1 && \
	cp node_modules/pele/dist/pele.js $(CURDIR)/utils/pele-og/vendor/pele.js && \
	cp node_modules/pele/LICENSE $(CURDIR)/utils/pele-og/vendor/LICENSE && \
	v=$$(node -p "require('./node_modules/pele/package.json').version") && \
	printf 'pele %s — https://github.com/obsidianmd/pele (dist/pele.js, MIT). Update: make update-pele-og\n' "$$v" > $(CURDIR)/utils/pele-og/vendor/VERSION && \
	echo "pele $$v vendored" && rm -rf $$tmp

word-count:
	find content -type f -not -path '*/\.*' -name '*.md' -exec cat {} \; | wc -w

file-count:
	find content -name "*.md" -type f | wc -l

# --- SecondBrain vault (private, whole vault not just published) ---
SB         := $(HOME)/Simon/SecondBrain
SB_SCRIPTS := $(SB)/💡 Resources/🧮 Runbooks/Scripts

all-sb: ## SecondBrain vault full stats (delegates to vault Scripts `make all`)
	@$(MAKE) -C "$(SB_SCRIPTS)" all


updated-this-year:
	@year=$$(date +%Y); \
	count=$$(grep -l "^lastmod: $$year" content/*.md | wc -l); \
	echo "$$count notes updated in $$year"

#Test Backlinks where probelm occured. Fixed with latest `hugo-obsidian`
# UPDATE 2025-04-23; Fixed with update on https://github.com/sspaeti/hugo-obsidian
#somehow the index is not correctly shown: 
# - open source projects engineeing project does not show backlink to poeple od data engineering...if make prepare-python is used, it works.......[
# - "Continuous Notes" only has one backlink, eventhoug in Obsidian it has many more (feedback loop, digital garden)
# - semantic layer does not show backlinks, only one, although there are 10 of them, as e.g. data virtualization is one of them.
# Workaround: If I rename the file in Obsidian, and rename it back to its origin. It will correctly create backlinks again. Not sure where the problem is. The linkindex.json seems to look good already with all paths included.

stop-brain: ## kill any running hugo server to prevent localhost URLs in production (when dedp book is running)
	-pkill -f "hugo server"

run: ## run hugo from a clean state
	hugo --gc && hugo server --enableGitInfo --minify

serve-only: run

hugo-generate: ## generate hugo from clean but don't run
	rm -rf resources/_gen/assets #helps prevent localhost:1313 in deployed website if accidentally an old hugo process running or from my book (keeps resources/_gen/images: the resized note images are content-hashed and slow to regenerate)
	hugo --gc #one build; a second plain `hugo` after it produced byte-identical output (verified 2026-09-14)
	@bash utils/check-trailing-slash.sh public

check-trailing-slash: ## list internal links without trailing slash in public/ (each is a 301; wikilinks get the slash in textprocessing.html)
	@bash utils/check-trailing-slash.sh public

purge-cdn: ## Purge Bunny CDN cache for ssp.sh/brain only (all brain pages)
	@if [ -z "$$BUNNY_API_KEY" ] || [ -z "$$BUNNY_ZONE_SSP" ]; then \
		echo "Skipping CDN purge (set BUNNY_API_KEY and BUNNY_ZONE_SSP to enable)"; \
	else \
		curl -s -X POST "https://api.bunny.net/purge?url=https://www.ssp.sh/brain/*&async=true" \
			-H "AccessKey: $$BUNNY_API_KEY" && \
		echo "CDN cache purged for ssp.sh/brain/*"; \
	fi

purge-cdn-changed: ## Purge only brain notes changed since last purge (tracks timestamp locally)
	python utils/purge_cdn.py

purge-cdn-today: ## Purge all brain notes updated today (legacy, date-only granularity)
	@if [ -z "$$BUNNY_API_KEY" ]; then \
		echo "BUNNY_API_KEY not set"; exit 1; \
	fi; \
	today=$$(date +%Y-%m-%d); \
	count=0; \
	grep -rl "^lastmod: $$today" content/*.md 2>/dev/null | while IFS= read -r file; do \
		slug=$$(basename "$$file" .md | tr '[:upper:]' '[:lower:]' | sed 's/ /-/g; s/[()]//g'); \
		curl -s -X POST "https://api.bunny.net/purge?url=https://www.ssp.sh/brain/$$slug&async=true" \
			-H "AccessKey: $$BUNNY_API_KEY"; \
		curl -s -X POST "https://api.bunny.net/purge?url=https://www.ssp.sh/brain/$$slug/&async=true" \
			-H "AccessKey: $$BUNNY_API_KEY"; \
		echo "Purged: ssp.sh/brain/$$slug"; \
		count=$$((count + 1)); \
	done; \
	total=$$(grep -rl "^lastmod: $$today" content/*.md 2>/dev/null | wc -l); \
	curl -s -X POST "https://api.bunny.net/purge?url=https://www.ssp.sh/brain/&async=true" \
		-H "AccessKey: $$BUNNY_API_KEY"; \
	echo "Purged brain index + $$total notes updated $$today"

SERVER  := sspaeti@ssp.sh:~/www/ssp/brain
# Mirror of the last upload (gitignored, ~580 MB). Hugo rewrites every file on
# each build, so straight from public/ rsync's size+mtime quick check fails on
# all ~5,300 files and the server re-reads and rewrites ~570 MB per deploy.
# `upload-mirror` syncs public/ into the mirror by checksum *without* -t:
# unchanged files are left alone (old mtime kept), changed ones are copied
# (new mtime). Uploading from the mirror lets the quick check skip everything
# that did not change (0.2 s locally, no server hashing). Content is identical
# to public/ (`rsync -rcn public/ public.last/` lists nothing). The first
# upload after creating the mirror is a full one, like before.
LAST    := public.last
UPLOAD_PROTECT := --filter='P /js/***' --filter='P /styles/***' --filter='P /indices/***' --filter='P /styles.*.min.css' --filter='P /notes/***'
IMG_SKIP_COMPRESS := --skip-compress=jpg,jpeg,png,gif,webp,avif,ico,woff,woff2

check-private: ## fail if a host from the gitignored .private-hosts is in public/
	@bash utils/check-private-hosts.sh public

upload-mirror: check-private ## sync public/ into $(LAST) by checksum, keeping the mtime of unchanged files
	@mkdir -p $(LAST)
	rsync -rlpgoD --checksum --delete --exclude='/_img/' public/ $(LAST)/

upload: upload-mirror ## upload to server (preserves old hashed /js/, /styles/, /indices/, /notes/ image variants and root styles.*.min.css so stale CDN/browser HTML keeps working)
	rsync -avz --delete \
		--exclude='/_img/' \
		$(UPLOAD_PROTECT) \
		$(LAST)/ $(SERVER)
	rsync -av --delete --size-only \
		$(IMG_SKIP_COMPRESS) \
		public/_img/ $(SERVER)/_img

upload-clean: upload-mirror ## upload with full delete (removes orphaned hashed assets — pair with `make purge-cdn` or stale HTML will 404)
	rsync -avz --delete --exclude='/_img/' $(LAST)/ $(SERVER)
	rsync -av --delete --size-only \
		$(IMG_SKIP_COMPRESS) \
		public/_img/ $(SERVER)/_img

# Iosevka webfonts. Source: utils/fonts/iosevka-src/ (the Iosevka 20.0.0 files
# shipped since 2026-07, see utils/fonts/README.md). Two deployed faces per
# weight/style, split by unicode-range in assets/styles/base.scss:
#   iosevka-<face>.woff2        every codepoint of the source (~67 KB)
#   iosevka-<face>-latin.woff2  Latin/punctuation/currency/arrows (~46 KB, preloaded)
# Both drop the stylistic-set / character-variant glyphs (cvXX/ssXX/language
# ligation sets) that no stylesheet enables; rendering is pixel-identical.
# NOT generated from static/fonts/woff2/iosevka-*-full.woff2: that is a different
# Iosevka build whose arrows, box drawing and block glyphs differ.
# The blog copies the result (`make sync-fonts` there), so the files are
# byte-identical on both sites. Needs fonttools (`pyftsubset`).
IOSEVKA_LATIN_UNICODES := U+0000-017F,U+2000-206F,U+20A0-20CF,U+2190-21FF,U+FB00-FB4F
# NWID/WWID (Iosevka's narrow/wide width features) must stay: without them Chrome
# renders ~200 arrow, box-drawing and block glyphs differently (verified per glyph).
IOSEVKA_FEATURES       := calt,ccmp,kern,liga,dlig,frac,dnom,numr,lnum,onum,locl,mark,mkmk,NWID,WWID
fonts-subset: ## Regenerate static/fonts/woff2/iosevka-{regular,bold,italic,bolditalic}{,-latin}.woff2 from utils/fonts/iosevka-src/
	for face in regular bold italic bolditalic; do \
	  pyftsubset utils/fonts/iosevka-src/iosevka-$$face.woff2 \
	    --unicodes='*' --layout-features='$(IOSEVKA_FEATURES)' \
	    --flavor=woff2 --output-file=static/fonts/woff2/iosevka-$$face.woff2; \
	  pyftsubset utils/fonts/iosevka-src/iosevka-$$face.woff2 \
	    --unicodes='$(IOSEVKA_LATIN_UNICODES)' --layout-features='$(IOSEVKA_FEATURES)' \
	    --flavor=woff2 --output-file=static/fonts/woff2/iosevka-$$face-latin.woff2; \
	done
	ls -la static/fonts/woff2/iosevka-*.woff2 | grep -v full

lighthouse: ## Lighthouse mobile+desktop against a local gzip build (hugo server has no compression, so it under-reports; pass P=<slug>/ for a note)
	utils/lighthouse.sh $(P)

compress-gallery: ## Compress gallery images in-place (run once; only downsizes, never upscales)
	find content/_img/todays-office -type f \( -iname "*.jpg" -o -iname "*.jpeg" \) \
	  -exec magick {} -resize 1920x1920\> -quality 78 -strip {} \;

serve: prepare run
serve-old: prepare-python run


upload-only: hugo-generate upload ## quick redeploy; skips prepare, so it ships the bluesky map as last indexed
# prepare (vault + git, ~5 s) and bsky-index (network, ~14 s) are independent, so
# they run concurrently; hugo-generate reads data/bsky_posts.json and must wait
# for both, hence the second $(MAKE) line.
deploy: stop-brain ## full deploy: prepare ∥ bsky-index, then build, upload, purge changed notes
	$(MAKE) -j2 prepare bsky-index
	$(MAKE) hugo-generate upload purge-cdn-changed
deploy-clean: stop-brain ## deploy and remove orphaned hashed assets (full purge required — may briefly break stale HTML until purge propagates)
	$(MAKE) -j2 prepare bsky-index
	$(MAKE) hugo-generate upload-clean purge-cdn
