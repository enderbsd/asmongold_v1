.DEFAULT_GOAL := help
SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
MAKEFLAGS += --no-builtin-rules
.SUFFIXES:

ifndef IN_NIX_SHELL
# Outside the dev shell: rerun each goal inside it (flake.nix), so here and CI share one Bazel.
Makefile: ;
%:
	@nix develop --command $(MAKE) --no-print-directory $@
else

# A file a family of targets, named for it; help lists them in this order.
FAMILIES := check game
include Makefile.build $(FAMILIES:%=Makefile.%)

# Each target and the variables it takes: what follows its `## `.
help:
	@awk '/^[a-z-]+:.*##/ { name = $$0; sub(/:.*/, "", name); sub(/^.*## ?/, ""); \
		line = sprintf("%-10s %s", name, $$0); sub(/ +$$/, "", line); print line }' \
		$(FAMILIES:%=Makefile.%) Makefile

clean: ##
	bazel clean
	rm -rf dist $(CARGO_PINNED)

.PHONY: help clean

endif
