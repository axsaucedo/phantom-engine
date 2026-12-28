.DEFAULT_GOAL := help
.PHONY: help setup build run timeline dashboard disk towers snake gallery monitor test test-examples lint film clean install start serve tests spike spike-app spike-play spike-skia spike-measure

install: setup
start serve: run
tests: test

help: ## list the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "%-14s %s\n", $$1, $$2}'

E2D := $(CURDIR)/tmp/target/release/e2d

setup: ## look whether all is there that the build needs, and fetch once what is not: Skia, 16 MB, and the crates
	@sh $(CURDIR)/build.sh setup

build: ## build e2d into tmp/target/release
	@sh $(CURDIR)/build.sh build

run: build ## run an application in this pane: make run A=/path/of/app.js, F="--fps 30" for flags. Without A it is the gallery of the components
	@$(E2D) $(F) $(or $(A),$(CURDIR)/apps/gallery/gallery.js)

timeline: build ## what the agents did over hours and days: make timeline A="--days 2"
	@$(E2D) $(CURDIR)/examples/timeline/timeline.js $(A)

dashboard: build ## the sessions of this ph as a map from the phantom, and who waits for you: make dashboard A="--data FILE" for a made list
	@$(E2D) $(CURDIR)/apps/dashboard/dashboard.js $(A)

disk: build ## where the space of a folder goes: make disk A=FOLDER, else this one
	@$(E2D) $(CURDIR)/examples/disk/disk.js $(or $(A),$(CURDIR))

towers: build ## a tower defence game. It rests only after 15 minutes without a hand, since a player also watches
	@$(E2D) --rest 900 $(CURDIR)/examples/towers/towers.js $(A)

snake: build ## the snake, for a pane beside agents that work. A game is kept when you quit
	@$(E2D) $(CURDIR)/apps/snake/snake.js $(A)

gallery: build ## the components of the library to look at and to try, page by page
	@$(E2D) $(CURDIR)/apps/gallery/gallery.js

monitor: build ## a made build as it happens. For yours: python3 <this folder>/examples/monitor/monitor.py -j4 TARGET, in its folder
	@env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL E2D=$(E2D) python3 $(CURDIR)/examples/monitor/monitor.py $(or $(A),-j3 -f $(CURDIR)/examples/monitor/demo.mk) || :

CHECKS := guard floor hit text letters lines pieces names world links paste told size moves ask judge apps pictures ends memory snake ui map spin ground gallery
TIMED := full pace glide tears spin_ph projects dashboard
EXAMPLES := monitor monitor_steps disk disk_scan disk_pane disk_hues timeline_sessions towers

# The first list two at a time, and the second, which measures time, one by one.
define check
printf '%s\n' $(1) | xargs -P2 -I% sh -c 'out=$$(python3 $(CURDIR)/check/%.py 2>&1); r=$$?; echo "== %"; echo "$$out"; exit $$r' || bad=1; \
	for c in $(2); do echo "== $$c"; python3 $(CURDIR)/check/$$c.py || bad=1; done
endef

test: build ## all checks, each of which drives the real program from outside, in about ten minutes: make test, or C=guard for one of them. Those of the examples run too if src/ or lib/ differs from main
	@bad=0; $(call check,$(or $(C),$(CHECKS)),$(if $(C),,$(TIMED))); \
	$(if $(C),,git -C $(CURDIR) diff --quiet main -- src lib || { $(call check,$(EXAMPLES),timeline); };) exit $$bad

test-examples: build ## the checks of the examples
	@bad=0; $(call check,$(EXAMPLES),timeline); exit $$bad

lint: ## clippy, and every warning is a mistake
	@sh $(CURDIR)/build.sh clippy -- -D warnings

film: build ## draw the films of the README anew, without a screen: make film, or A=towers for one of them
	@python3 $(CURDIR)/docs/film.py $(A)

clean: ## remove what build, test and film made. What make setup fetched into tmp stays
	@rm -rf $(CURDIR)/tmp/target $(CURDIR)/tmp/check $(CURDIR)/tmp/film $(CURDIR)/tmp/apps $(CURDIR)/tmp/play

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
