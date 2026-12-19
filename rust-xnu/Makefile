# Included by the root Makefile only for explicit Rust candidate targets.
# No Apple SDK lookup and no production kernel source selection occurs here.
RUST_PYTHON ?= python3
RUST_TARGET ?= x86_64-unknown-none
RUST_COMPONENTS ?= all
RUST_OUTPUT ?= $(SRCROOT)/rust-xnu/target/aggregate-$(RUST_TARGET)
RUST_TAGGED ?= 0
RUST_AGGREGATE_TOOL := $(SRCROOT)/rust-xnu/tools/aggregate.py

.PHONY: rust-inventory rust-candidate rust-candidate-test rust-kernel
rust-inventory:
	$(RUST_PYTHON) $(RUST_AGGREGATE_TOOL) inventory

rust-candidate:
	$(RUST_PYTHON) $(RUST_AGGREGATE_TOOL) build --target "$(RUST_TARGET)" --components "$(RUST_COMPONENTS)" --out "$(RUST_OUTPUT)" $(if $(filter 1,$(RUST_TAGGED)),--tagged,)

rust-candidate-test:
	$(RUST_PYTHON) $(SRCROOT)/rust-xnu/tools/test_aggregate.py

rust-kernel:
	$(RUST_PYTHON) $(RUST_AGGREGATE_TOOL) native --target "$(RUST_TARGET)"
