.DEFAULT_GOAL := help
.PHONY: help setup build plugin run timeline dashboard disk towers snake gallery monitor test test-all test-plain test-timed test-examples lint film clean install start serve tests

install: setup
start serve: run
tests: test

help: ## list the targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F ':.*## ' '{printf "%-14s %s\n", $$1, $$2}'

E2D := $(CURDIR)/tmp/target/release/e2d
# The real Python, looked up once and only where it is needed, since python3 can be a script that looks for a version at each start, as that of pyenv is.
PY = $(eval PY := $(or $(shell python3 -c 'import sys; print(sys.executable)'),python3))$(PY)

setup: ## look whether all is there that the build needs, and fetch once what is not: Skia, 16 MB, and the crates
	@sh $(CURDIR)/build.sh setup

build: ## build e2d into tmp/target/release
	@sh $(CURDIR)/build.sh build

plugin: build ## the dashboard as a plugin of ph, with e2d in it, in tmp/plugin/dashboard: ph plugins add takes that folder
	@to="$(CURDIR)/tmp/plugin/dashboard" && rm -rf "$$to" && mkdir -p "$$to" && cp "$(E2D)" "$(CURDIR)/LICENSE" "$(CURDIR)/NOTICE" "$(CURDIR)/apps/dashboard/plugin.conf" "$(CURDIR)/apps/dashboard/dashboard.js" "$$to/" \
	&& git -C "$$to" init -q && git -C "$$to" add -A && git -C "$$to" -c user.name=e2d -c user.email=e2d@localhost -c commit.gpgsign=false -c core.hooksPath=/dev/null commit -qm "the dashboard, built from $$(git -C "$(CURDIR)" rev-parse --short HEAD)" && echo "now: ph plugins add \"$$to\""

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
	@env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL E2D=$(E2D) $(PY) $(CURDIR)/examples/monitor/monitor.py $(or $(A),-j3 -f $(CURDIR)/examples/monitor/demo.mk) || :

CHECKS := clean guard floor hit text letters lines pieces names world links paste told size moves ask judge apps pictures ends memory ui map spin ground gallery
TIMED := full pace glide tears spin_ph projects dashboard snake
EXAMPLES := monitor monitor_steps disk disk_pane disk_hues timeline_sessions towers
# Two of the examples run alone: disk_scan holds the size of this folder against du, and others beside it write there. timeline measures time.
ALONE := disk_scan timeline
# Those of the examples run too if src/ or lib/ differs from main.
SAME := git -C $(CURDIR) diff --quiet main -- src lib

# A few at a time, for those that measure no time, and one by one for those that do. RAN gets the code and the name of each, for test-all to count.
JOBS := 2
# Its folder comes first in the path, for the programs that start python3 by its name.
check = PATH="$(dir $(PY)):$$PATH" $(PY) $(CURDIR)/check/$(1).py
RAN := /dev/null
# $(1) at a time. One that ends well without a single ok has tried nothing, and is red. The last word is 0 or 1, since xargs stops at 255.
some = printf '%s\n' $(2) | xargs -P$(1) -n1 sh -c 'out=$$($(call check,$$1) 2>&1); r=$$?; echo "== $$1"; printf "%s\n" "$$out"; \
	[ $$r != 0 ] || printf "%s\n" "$$out" | grep -q "^ok" || { echo "FAIL  $$1 tried nothing"; r=1; }; echo "$$r $$1" >> "$(RAN)"; [ $$r = 0 ]' sh || bad=1;
two = $(call some,$(JOBS),$(1))
one = $(call some,1,$(1))

test: build ## all checks, each of which drives the real program from outside, in about 15 minutes: make test, or C=guard for one of them. It is test-plain and then test-timed
	@bad=0; $(if $(C),$(call two,$(C)),$(call two,$(CHECKS)) $(SAME) || { $(call two,$(EXAMPLES)) }; $(call one,$(TIMED)) $(SAME) || { $(call one,$(ALONE)) };) exit $$bad

test-plain: build ## the checks that measure no time. They can run beside other work
	@bad=0; $(call two,$(CHECKS)) $(SAME) || { $(call two,$(EXAMPLES)) }; exit $$bad

test-timed: build ## the checks that measure time, one by one. They need a quiet machine and normal priority
	@bad=0; $(call one,$(TIMED)) $(SAME) || { $(call one,$(ALONE)) }; exit $$bad

test-examples: build ## the checks of the examples
	@bad=0; $(call two,$(EXAMPLES)) $(call one,$(ALONE)) exit $$bad

# All of check/, whatever differs from main. A file there that is in none of the lists above turns it red. The .test files are run by the check of their
# application, and Rust has no tests of its own here. What needs ph or phootprint fails by name without it.
# Not in it: the scripts of the spikes in .github/adrs/, among them check.py of stage and tears.py of ghostty, which try programs of the first design round
# that nothing builds any more. check.py of play is in it: apps runs it on e2d.
test-all: JOBS := 4
test-all: RAN := $(CURDIR)/tmp/check/ran
test-all: build ## every check there is, with a count at the end. Those that measure time come last and alone, and need a quiet machine
	@mkdir -p "$(CURDIR)/tmp/check"; : > "$(RAN)"; $(call two,$(CHECKS) $(EXAMPLES)) $(call one,$(TIMED) $(ALONE)) \
	for f in "$(CURDIR)"/check/*.py; do c=$$(basename "$$f" .py); [ $$c = lib ] || grep -q " $$c$$" "$(RAN)" || { echo "DID NOT RUN  $$c"; echo "- $$c" >> "$(RAN)"; }; done; \
	awk '$$1 == "-" { no++; next } $$1 { bad++; print "FAILED  " $$2; if ($$1 > worst) worst = $$1; next } { good++ } \
		END { printf "%d passed, %d failed, %d did not run\n", good, bad, no; exit worst ? worst : no > 0 }' "$(RAN)"

# Without cargo fmt --check: the project has never used it. It would change 465 places in all of src/, and every open branch would collide with that.
# ruff looks for what is wrong and not for style: what does not parse, and names that are unused or unknown. F403 and F405 only say that the checks take
# all of check/lib.py with a star, which they do on purpose.
# Of the spikes only the two files that the checks use, since the others are a record of what was tried. JavaScript has no linter here: the checks run each application.
SPIKES := $(CURDIR)/.github/adrs/001-engine-2d/research/spikes
PYTHON := $(CURDIR)/check $(CURDIR)/docs $(CURDIR)/examples $(SPIKES)/play/check.py $(SPIKES)/shared/measure.py
SHELLS := $(CURDIR)/build.sh $(CURDIR)/examples/monitor/line.sh
lint: ## clippy, ruff and shellcheck, and every warning is a mistake
	@bad=0; sh $(CURDIR)/build.sh clippy -- -D warnings || bad=1; \
	if ruff --version >/dev/null 2>&1; then ruff check -q --isolated --no-cache --select E9,F --ignore F403,F405 $(PYTHON) || bad=1; \
	else echo "ruff is missing, so Python is only parsed"; PYTHONPYCACHEPREFIX=$(CURDIR)/tmp/pycache $(PY) -m compileall -q $(PYTHON) || bad=1; fi; \
	if shellcheck --version >/dev/null 2>&1; then shellcheck $(SHELLS) || bad=1; \
	else echo "shellcheck is missing, so shell is only parsed"; for f in $(SHELLS); do sh -n $$f || bad=1; done; fi; exit $$bad

film: build ## draw the films of the README anew, without a screen: make film, or A=towers for one of them
	@$(PY) $(CURDIR)/docs/film.py $(A)

clean: ## remove what build, test and film made. What make setup fetched into tmp stays
	@rm -rf "$(CURDIR)/tmp/target" "$(CURDIR)/tmp/check" "$(CURDIR)/tmp/film"
