.DEFAULT_GOAL := help
.PHONY: help setup build plugin run timeline dashboard disk towers snake gallery monitor test test-plain test-timed test-examples lint film clean install start serve tests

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
	@env -u MAKEFLAGS -u MFLAGS -u MAKELEVEL E2D=$(E2D) python3 $(CURDIR)/examples/monitor/monitor.py $(or $(A),-j3 -f $(CURDIR)/examples/monitor/demo.mk) || :

CHECKS := clean guard floor hit text letters lines pieces names world links paste told size moves ask judge apps pictures ends memory ui map spin ground gallery
TIMED := full pace glide tears spin_ph projects dashboard snake
EXAMPLES := monitor monitor_steps disk disk_scan disk_pane disk_hues timeline_sessions towers
# Those of the examples run too if src/ or lib/ differs from main.
SAME := git -C $(CURDIR) diff --quiet main -- src lib

# Two at a time, for those that measure no time, and one by one for those that do.
two = printf '%s\n' $(1) | xargs -P2 -I% sh -c 'out=$$(python3 $(CURDIR)/check/%.py 2>&1); r=$$?; echo "== %"; echo "$$out"; exit $$r' || bad=1;
one = for c in $(1); do echo "== $$c"; python3 $(CURDIR)/check/$$c.py || bad=1; done;

test: build ## all checks, each of which drives the real program from outside, in about 15 minutes: make test, or C=guard for one of them. It is test-plain and then test-timed
	@bad=0; $(if $(C),$(call two,$(C)),$(call two,$(CHECKS)) $(SAME) || { $(call two,$(EXAMPLES)) }; $(call one,$(TIMED)) $(SAME) || { $(call one,timeline) };) exit $$bad

test-plain: build ## the checks that measure no time. They can run beside other work
	@bad=0; $(call two,$(CHECKS)) $(SAME) || { $(call two,$(EXAMPLES)) }; exit $$bad

test-timed: build ## the checks that measure time, one by one. They need a quiet machine and normal priority
	@bad=0; $(call one,$(TIMED)) $(SAME) || { $(call one,timeline) }; exit $$bad

test-examples: build ## the checks of the examples
	@bad=0; $(call two,$(EXAMPLES)) $(call one,timeline) exit $$bad

lint: ## clippy, and every warning is a mistake
	@sh $(CURDIR)/build.sh clippy -- -D warnings

film: build ## draw the films of the README anew, without a screen: make film, or A=towers for one of them
	@python3 $(CURDIR)/docs/film.py $(A)

clean: ## remove what build, test and film made. What make setup fetched into tmp stays
	@rm -rf "$(CURDIR)/tmp/target" "$(CURDIR)/tmp/check" "$(CURDIR)/tmp/film"
