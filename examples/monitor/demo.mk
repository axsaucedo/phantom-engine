# A made build to look at: python3 monitor.py -j3 -f demo.mk, and with FAIL=1 one that fails. It only sleeps and writes nothing.
PARTS := core net draw store text input audio image
.PHONY: all format lint assets docs app test package $(PARTS)
all: test package
format:
	@sleep 0.8; echo formatted 14 files
lint: format
	@echo checking types; sleep 1.5; echo no warnings
assets:
	@for i in $$(seq 12); do echo "$$i of 12 pictures"; sleep 0.4; done
$(PARTS): lint
	@echo "compiling $@"; sleep 1.2
docs: format
	@sleep 2; echo 12 pages
app: $(PARTS) assets
	@echo linking; sleep 1.5; echo "app is 3.4 MiB"
test: app
	@echo "running 40 tests"; for i in $$(seq 40); do echo "test case_$$i ... ok"; sleep 0.1; done; if [ "$(FAIL)" ]; then echo "test case_41 ... FAILED: expected 3 and got 4"; exit 1; fi
package: test docs
	@echo packing; sleep 1; echo ready
