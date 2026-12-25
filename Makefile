.PHONY: help spike spike-app spike-measure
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

spike-measure: ## measure a spike in a ph of its own: make spike-measure S=ways A=2
	@$(CARGO) && python3 $(SPIKES)/shared/measure.py 5 60 $(CURDIR)/tmp/target/release/$(S) $(A)
