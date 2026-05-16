.PHONY: all check lint clippy test test-fast fmt clean build release setup check-hooks verify

# ── Setup (run once per clone) ──────────────────────────

setup:
	@git init . 2>/dev/null || true
	@git config core.hooksPath hooks
	@echo "✅ Pre-commit hook enabled (hooks/pre-commit)"

check-hooks:
	@if [ "$$(git config core.hooksPath)" != "hooks" ]; then \
		echo "❌ Pre-commit hook not configured. Run: make setup"; exit 1; \
	fi

# ── Full cycle ──────────────────────────────────────────

all: fmt check lint test
	@echo "✅ All checks passed"

verify: fmt clippy test
	@echo "✅ Verification passed"

# ── Build ───────────────────────────────────────────────

check: check-hooks
	cargo check --workspace

build: check-hooks
	cargo build --workspace

release: check-hooks
	cargo build --workspace --release

# ── Quality ─────────────────────────────────────────────

fmt:
	cargo fmt --all

clippy:
	cargo clippy --workspace -- -D warnings

lint: clippy

test-fast: check-hooks
	cargo test --lib --workspace

test:
	@bash -c '\
	cargo test --workspace 2>&1 | tee /tmp/veld-test-output.txt; \
	STATUS=$${PIPESTATUS[0]}; \
	if [ $$STATUS -ne 0 ]; then \
		echo "❌ Tests failed (exit code $$STATUS)"; \
		exit 1; \
	fi; \
	if grep -qE "[1-9][0-9]* ignored" /tmp/veld-test-output.txt; then \
		echo "❌ FATAL: tests were skipped/ignored — all tests must run"; \
		exit 1; \
	fi; \
	echo "  ✅ All tests passed, none ignored"'

# ── Clean ───────────────────────────────────────────────

clean:
	cargo clean
