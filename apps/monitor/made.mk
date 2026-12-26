# What the checks of monitor watch. A step that waits goes on when there is a file "go-" and its name, and for no more than 20 s without.
WAIT = for i in $$(seq 200); do [ -e go-$@ ] && break; sleep 0.1; done
.PHONY: all gen unit docs pack
all: pack docs
gen:
	@echo gen has begun; $(WAIT); echo gen is over
old.txt:
	touch $@
unit: gen old.txt
	@for i in 1 2 3; do echo "$$i of 40"; done; $(WAIT); printf 'a file, 20%%\r\033[31ma file, 100%% there\033[0m\n'
docs: gen
	@for i in $$(seq 60); do echo "page $$i"; done
pack: unit
	@echo packs; [ -e good ] || exit 3
