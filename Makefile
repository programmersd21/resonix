.PHONY: help build release test clean check fmt lint doc run install

help:
	@echo "Resonix Development Commands"
	@echo ""
	@echo "Usage: make [target]"
	@echo ""
	@echo "Targets:"
	@echo "  help        Show this help message"
	@echo "  build       Build debug binary"
	@echo "  release     Build optimized release binary"
	@echo "  test        Run all tests"
	@echo "  test-lib    Run library tests only"
	@echo "  test-int    Run integration tests only"
	@echo "  check       Quick check without building"
	@echo "  clean       Remove build artifacts"
	@echo "  fmt         Format code with rustfmt"
	@echo "  lint        Run clippy linter"
	@echo "  doc         Generate and open documentation"
	@echo "  run         Run debug binary"
	@echo "  release-run Run release binary"
	@echo "  install     Install via cargo install"
	@echo "  all         Build, test, and lint (CI equivalent)"
	@echo ""

# Build targets
build:
	cargo build

release:
	cargo build --release

# Testing
test:
	cargo test

test-lib:
	cargo test --lib

test-int:
	cargo test --test '*'

# Validation
check:
	cargo check

fmt:
	cargo fmt

lint:
	cargo clippy -- -D warnings

doc:
	cargo doc --no-deps --open

# Cleaning
clean:
	cargo clean

# Running
run: build
	./target/debug/resonix

release-run: release
	./target/release/resonix

# Installation
install:
	cargo install --path .

# CI equivalent: build, test, lint
all: check fmt lint test
	@echo "✅ All checks passed!"

.DEFAULT_GOAL := help
