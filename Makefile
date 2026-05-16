.PHONY: all check lint clippy test test-fast fmt clean build release setup check-hooks verify audit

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

# ── Architecture Audit ──────────────────────────────────

audit: fmt clippy
	@echo "── Checking line counts (max 240 code lines) ──"
	@FAIL=0; \
	for f in $$(find veld-core/src veld-render/src veld-widgets/src -name '*.rs'); do \
		LINES=$$(sed '/^\s*$$/d; /^\s*\/\//d' "$$f" | wc -l); \
		if [ "$$LINES" -gt 240 ]; then \
			echo "❌ $$f: $$LINES code lines (max 240)"; FAIL=1; \
		fi; \
	done; \
	if [ $$FAIL -eq 1 ]; then exit 1; fi; \
	echo "  ✅ All files under 240 code lines"
	@echo "── Checking for panic paths (.unwrap/.expect) ──"
	@HITS=$$(grep -rn '\.unwrap()\|\.expect(' veld-core/src veld-widgets/src \
		--include='*.rs' | grep -v '#\[test\]\|#\[cfg(test)\]\|mod tests\|// ok:' | grep -v 'unwrap_or_else' || true); \
	if [ -n "$$HITS" ]; then \
		echo "❌ Panic paths found:"; echo "$$HITS"; exit 1; \
	fi; \
	echo "  ✅ No unwrap/expect in non-test code"
	@echo "── Checking for unsafe blocks ──"
	@HITS=$$(grep -rn 'unsafe\s*{' veld-core/src veld-widgets/src --include='*.rs' || true); \
	if [ -n "$$HITS" ]; then \
		echo "❌ Unsafe blocks found:"; echo "$$HITS"; exit 1; \
	fi; \
	echo "  ✅ No unsafe in core/widgets"
	@echo "══════════════════════════════════════════════════"
	@echo "✅ Automated audit passed"
	@echo "📋 Manual checklist: .kiro/steering/sop-audit.md"
