.DEFAULT_GOAL := help
SHELL := bash
.SHELLFLAGS := -eu -o pipefail -c
MAKEFLAGS += --no-builtin-rules
.SUFFIXES:

ifndef IN_NIX_SHELL
# Outside the dev shell: rerun the goals inside it (flake.nix), all in one make, so here and CI share one Bazel.
Makefile: ;
$(or $(firstword $(MAKECMDGOALS)),help):
	@nix develop --command $(MAKE) --no-print-directory $(MAKECMDGOALS)
$(wordlist 2,$(words $(MAKECMDGOALS)),$(MAKECMDGOALS)): ; @:
else

# A file a family of targets, named for it; help lists them in this order.
FAMILIES := check client servers web release
include Makefile.build $(FAMILIES:%=Makefile.%)

# Each target and the variables it takes: what follows its `## `.
help:
	@awk '/^[a-z-]+:.*##/ { name = $$0; sub(/:.*/, "", name); sub(/^.*## ?/, ""); \
		line = sprintf("%-16s %s", name, $$0); sub(/ +$$/, "", line); print line }' \
		$(FAMILIES:%=Makefile.%) Makefile

clean: ## Bazel's output bases, the staged image, dist/
	@for base in $(OUTPUT_BASES); do [ ! -d "$$base" ] || bazel --output_base="$$base" clean --expunge; done
	rm -rf dist $(SERVERS_STAGE) $(CARGO_PINNED)

.PHONY: help clean

endif
