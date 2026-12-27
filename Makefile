.DEFAULT_GOAL := help
.PHONY: help setup build run home tab timeline dashboard disk towers gallery monitor test lint film clean install start serve tests spike spike-app spike-play spike-skia spike-measure

install: setup
start serve: run
tests: test

help: ## list the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "%-14s %s\n", $$1, $$2}'

E2D := $(CURDIR)/tmp/target/release/e2d

setup: ## look whether all is there that the build needs. The build itself fetches the crates and Skia, unless E2D_VENDOR names a folder that has them
	@cargo --version && python3 -c 'import numpy, PIL' && { [ -z "$(E2D_VENDOR)" ] || ls $(E2D_VENDOR)/downloads/skia/skia-binaries-*.tar.gz $(E2D_VENDOR)/resolve/home >/dev/null; } && echo "all is there"

build: ## build e2d into tmp/target/release
	@sh $(CURDIR)/build.sh build

run: build ## run an application in this pane: make run A=/path/of/app.js, F="--fps 30" for flags. Without A it is the gallery of the components
	@$(E2D) $(F) $(or $(A),$(CURDIR)/apps/gallery/gallery.js)

# Two at a time, but for those that measure time.
home: build ## the orb and the map of your agents, in this pane. make tab opens it in a tab of its own, beside an agent
	@$(E2D) $(CURDIR)/apps/home/home.js $(A)

tab: build ## a tab in this ph with an agent at the left and home at the right, or the one that is there
	@E2D_BIN=$(E2D) sh $(CURDIR)/apps/home/open.sh

timeline: build ## what the agents did over hours and days: make timeline A="--days 2"
	@$(E2D) $(CURDIR)/apps/timeline/timeline.js $(A)

dashboard: build ## the sessions of this ph as a map from the phantom, and who waits for you: make dashboard A="--data FILE" for a made list
	@$(E2D) $(CURDIR)/apps/dashboard/dashboard.js $(A)

disk: build ## where the space of a folder goes: make disk A=FOLDER, else this one
	@$(E2D) $(CURDIR)/apps/disk/disk.js $(or $(A),$(CURDIR))

towers: build ## a tower defence game. It rests only after 15 minutes without a hand, since a player also watches
	@$(E2D) --rest 900 $(CURDIR)/apps/towers/towers.js $(A)

gallery: build ## the components of the library to look at and to try, page by page
	@$(E2D) $(CURDIR)/apps/gallery/gallery.js

monitor: build ## a made build as it happens. For yours: python3 <this folder>/apps/monitor/monitor.py -j4 TARGET, in its folder
	@env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL E2D=$(E2D) python3 $(CURDIR)/apps/monitor/monitor.py $(or $(A),-j3 -f $(CURDIR)/apps/monitor/demo.mk) || :

test: build ## all checks, each of which drives the real program from outside, in about ten minutes: make test, or C=guard for one of them
	@bad=0; printf '%s\n' $(or $(C),guard hit text letters paste told size moves ask judge apps pictures ends memory home monitor monitor_steps disk disk_scan disk_pane disk_hues timeline_sessions towers ui map spin gallery) | xargs -P2 -I% sh -c 'out=$$(python3 $(CURDIR)/check/%.py 2>&1); r=$$?; echo "== %"; echo "$$out"; exit $$r' || bad=1; \
	for c in $(if $(C),,pace tears spin_ph projects timeline dashboard); do echo "== $$c"; python3 $(CURDIR)/check/$$c.py || bad=1; done; exit $$bad

lint: ## clippy, and every warning is a mistake
	@sh $(CURDIR)/build.sh clippy -- -D warnings

film: build ## draw the films of the README anew, without a screen: make film, or A=towers for one of them
	@python3 $(CURDIR)/docs/film.py $(A)

clean: ## remove what build, test and film made. What make setup fetched into tmp stays
	@rm -rf $(CURDIR)/tmp/target $(CURDIR)/tmp/check $(CURDIR)/tmp/film $(CURDIR)/tmp/home-check $(CURDIR)/tmp/apps $(CURDIR)/tmp/play

SPIKES := $(CURDIR)/.github/adrs/001-engine-2d/research/spikes
CARGO := cargo build -q -j2 --release --offline --manifest-path $(SPIKES)/Cargo.toml --target-dir $(CURDIR)/tmp/target

spike: ## run a spike in this pane: make spike S=feel (ways mouse vector feel agents cost effects), A=fake for its arguments
	@$(CARGO) && $(CURDIR)/tmp/target/release/$(S) $(A)

APPS := $(CURDIR)/tmp/apps

spike-app: ## run an application that was built on stage in this pane: make spike-app A=both (both board graph ask map)
	@$(CARGO) && mkdir -p $(APPS) && cp $(SPIKES)/stage/built-b/* $(SPIKES)/stage/built-c/* $(SPIKES)/stage/map.py $(APPS)
	@$(CURDIR)/tmp/target/release/stage run $(if $(filter map ask,$(A)),--every 1) --watch $(APPS)/$(A).py python3 $(APPS)/$(A).py

PLAY := $(CURDIR)/tmp/play

spike-play: ## run something made with play in this pane: make spike-play A=script/storm (script, canvas or print, then / and panel, storm or bricks; orb/orb; show/ and board, shapes, glass or neon), F=--plain without the graphics card
	@$(CARGO) && mkdir -p $(PLAY) && cp -R $(SPIKES)/play/built/. $(SPIKES)/play/show $(PLAY)/
	@$(CURDIR)/tmp/target/release/play --in $(PLAY)/$(dir $(A)) $(F) $(if $(filter print/%,$(A)),run python3 $(notdir $(A)).py,$(notdir $(A)).js)

spike-skia: ## the trial of Skia in this pane: make spike-skia A=waves (or cards), q ends
	@sh $(SPIKES)/borrow/skia/build.sh && $(CURDIR)/tmp/skia-target/release/skia pane $(A)

spike-measure: ## measure a spike in a ph of its own: make spike-measure S=ways A=2
	@$(CARGO) && python3 $(SPIKES)/shared/measure.py 5 60 $(CURDIR)/tmp/target/release/$(S) $(A)
