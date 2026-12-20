# Included by the root Makefile only for explicit Rust candidate targets.
# No Apple SDK lookup and no production kernel source selection occurs here.
RUST_PYTHON ?= python3
RUST_TARGET ?= x86_64-unknown-none
RUST_COMPONENTS ?= all
RUST_OUTPUT ?= $(SRCROOT)/rust-xnu/target/aggregate-$(RUST_TARGET)
RUST_TAGGED ?= 0
# Must equal the native configuration, not the Cargo optimization profile.
MACH_ASSERT ?= 0
RUST_AGGREGATE_TOOL := $(SRCROOT)/rust-xnu/tools/aggregate.py

ifneq ($(RUST_TAGGED),0)
ifneq ($(RUST_TAGGED),1)
$(error RUST_TAGGED must be 0 or 1)
endif
endif

.PHONY: rust-inventory rust-candidate rust-candidate-test rust-kernel rust-ptrauth-check rust-arm64e-check
rust-inventory:
	$(RUST_PYTHON) $(RUST_AGGREGATE_TOOL) inventory

rust-candidate:
	$(RUST_PYTHON) $(RUST_AGGREGATE_TOOL) build --target "$(RUST_TARGET)" --components "$(RUST_COMPONENTS)" --out "$(RUST_OUTPUT)" --mach-assert "$(MACH_ASSERT)" $(if $(filter 1,$(RUST_TAGGED)),--tagged,)

rust-candidate-test:
	$(RUST_PYTHON) $(SRCROOT)/rust-xnu/tools/test_aggregate.py
	$(RUST_PYTHON) $(SRCROOT)/rust-xnu/tools/test_ptrauth_guard.py

# Both checks deliberately fail while native callback storage or target ABI is
# unverified. Neither selects production sources or approves an Apple image.
rust-ptrauth-check:
	$(RUST_PYTHON) $(SRCROOT)/rust-xnu/tools/ptrauth_guard.py check

rust-arm64e-check:
	$(RUST_PYTHON) $(SRCROOT)/rust-xnu/tools/arm64e_probe.py --out "$(SRCROOT)/rust-xnu/target/arm64e-probe"

rust-kernel:
	$(RUST_PYTHON) $(RUST_AGGREGATE_TOOL) native --target "$(RUST_TARGET)"

# Host-only, namespaced C/Rust parity; does not register a native component.
.PHONY: rust-zlib-test
rust-zlib-test:
	cargo test --manifest-path "$(SRCROOT)/rust-xnu/Cargo.toml" -p xnu-zlib --features oracle -- --nocapture
