.PHONY: help spike spike-measure
help: ## list the targets
	@grep -E '^[a-z-]+:.*##' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "%-10s %s\n", $$1, $$2}'

SPIKES := $(CURDIR)/.github/adrs/001-engine-2d/research/spikes
CARGO := cargo build -q -j2 --release --offline --manifest-path $(SPIKES)/Cargo.toml --target-dir $(CURDIR)/tmp/target

spike: ## run a spike in this pane: make spike S=feel (ways mouse vector feel agents cost), A=fake for its arguments
	@$(CARGO) && $(CURDIR)/tmp/target/release/$(S) $(A)

spike-measure: ## measure a spike in a ph of its own: make spike-measure S=ways A=2
	@$(CARGO) && python3 $(SPIKES)/shared/measure.py 5 60 $(CURDIR)/tmp/target/release/$(S) $(A)
