.PHONY: help spike spike-app spike-play spike-skia spike-measure
help: ## list the targets
	@grep -E '^[a-z-]+:.*##' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "%-10s %s\n", $$1, $$2}'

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
