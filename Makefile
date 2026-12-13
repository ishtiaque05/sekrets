UNAME_S := $(shell uname -s)
APP_NAME := sekrets
GUI_NAME := sekrets-gui
INSTALL_DIR ?= $(HOME)/.local/bin
BIN_PATH := $(INSTALL_DIR)/$(APP_NAME)
GUI_BIN_PATH := $(INSTALL_DIR)/$(GUI_NAME)

ifeq ($(UNAME_S),Darwin)
DATA_DIR := $(HOME)/Library/Application Support/sekrets
CONFIG_DIR := $(HOME)/Library/Application Support/sekrets
else
XDG_DATA_DIR := $(if $(XDG_DATA_HOME),$(XDG_DATA_HOME),$(HOME)/.local/share)
DATA_DIR := $(XDG_DATA_DIR)/sekrets
CONFIG_DIR := $(HOME)/.config/sekrets
endif

# Default target
all: build

# Show available local build, install, migration, and check targets
help:
	@echo "Sekrets Makefile targets:"
	@echo "  make install           Build release CLI + GUI (--locked) and install to $(INSTALL_DIR) (no sudo)"
	@echo "  make install-linux     Alias for 'make install'"
	@echo "  make install-debs      Build and install sekrets + sekrets-gui .deb packages via sudo apt"
	@echo "  make install-deb       Build and install sekrets CLI .deb package via sudo apt"
	@echo "  make install-deb-gui   Build and install sekrets-gui .deb package via sudo apt"
	@echo "  make uninstall         Remove installed binaries/desktop files (preserves vault by default)"
	@echo "  make build             Build release workspace (--locked)"
	@echo "  make test              Run full workspace test suite (--locked)"
	@echo "  make lint              Run clippy (-D warnings) and rustfmt check"
	@echo "  make migrate           Run vault migration command (upgrades v1 / legacy payloads with backup)"
	@echo "  make bundle-macos      Build target/macos/Sekrets.app"
	@echo "  make dmg-macos         Build universal macOS .dmg installer"
	@echo "  make build-android-ffi Build Android .so libs and generate UniFFI Kotlin bindings"
	@echo "  make build-ios-ffi     Build iOS XCFramework and generate UniFFI Swift bindings"
	@echo "  make clean             Remove target/ build artifacts (never touches user vault data)"

# Compile the Rust workspace in release mode
build:
	cargo build --release --workspace --locked

test:
	cargo test --workspace --locked -- --test-threads=4 --nocapture

# Alias for local Linux build and user installation
install-linux: install

# Install CLI and GUI binaries (and Linux desktop/icon assets) without sudo
install: build
	@mkdir -p "$(INSTALL_DIR)"
	install -m 755 "target/release/$(APP_NAME)" "$(BIN_PATH)"
	@echo "Installed $(APP_NAME) to $(BIN_PATH)"
	@if [ -f "target/release/$(GUI_NAME)" ]; then \
		install -m 755 "target/release/$(GUI_NAME)" "$(GUI_BIN_PATH)"; \
		echo "Installed $(GUI_NAME) to $(GUI_BIN_PATH)"; \
	fi
ifeq ($(UNAME_S),Darwin)
	@echo "Tip: run 'make bundle-macos' or 'make dmg-macos' to build target/macos/Sekrets.app"
else
	@mkdir -p "$(XDG_DATA_DIR)/applications" \
		"$(XDG_DATA_DIR)/icons/hicolor/scalable/apps" \
		"$(XDG_DATA_DIR)/icons/hicolor/64x64/apps" \
		"$(XDG_DATA_DIR)/icons/hicolor/256x256/apps" \
		"$(XDG_DATA_DIR)/icons/hicolor/512x512/apps"
	@if [ -f "assets/linux/sekrets-gui.desktop" ]; then \
		install -m 644 "assets/linux/sekrets-gui.desktop" "$(XDG_DATA_DIR)/applications/sekrets-gui.desktop"; \
	fi
	@if [ -f "assets/icons/sekrets.svg" ]; then \
		install -m 644 "assets/icons/sekrets.svg" "$(XDG_DATA_DIR)/icons/hicolor/scalable/apps/sekrets-gui.svg"; \
	fi
	@if [ -f "assets/icons/sekrets-64.png" ]; then \
		install -m 644 "assets/icons/sekrets-64.png" "$(XDG_DATA_DIR)/icons/hicolor/64x64/apps/sekrets-gui.png"; \
	fi
	@if [ -f "assets/icons/sekrets-256.png" ]; then \
		install -m 644 "assets/icons/sekrets-256.png" "$(XDG_DATA_DIR)/icons/hicolor/256x256/apps/sekrets-gui.png"; \
	fi
	@if [ -f "assets/icons/sekrets-512.png" ]; then \
		install -m 644 "assets/icons/sekrets-512.png" "$(XDG_DATA_DIR)/icons/hicolor/512x512/apps/sekrets-gui.png"; \
	fi
	@if command -v update-desktop-database >/dev/null 2>&1; then \
		update-desktop-database -q "$(XDG_DATA_DIR)/applications" >/dev/null 2>&1 || true; \
	fi
	@if command -v gtk-update-icon-cache >/dev/null 2>&1; then \
		gtk-update-icon-cache -q -f -t "$(XDG_DATA_DIR)/icons/hicolor" >/dev/null 2>&1 || true; \
	fi
endif

bundle-macos:
	./scripts/build-macos-bundle.sh

dmg-macos:
	./scripts/build-macos-bundle.sh --dmg

# Uninstall binaries (and desktop assets on Linux); preserve vault by default
uninstall:
	@if [ -f "$(BIN_PATH)" ]; then \
		rm -f "$(BIN_PATH)"; \
		echo "Removed $(BIN_PATH)"; \
	else \
		echo "$(APP_NAME) is not installed at $(BIN_PATH)"; \
	fi
	@if [ -f "$(GUI_BIN_PATH)" ]; then \
		rm -f "$(GUI_BIN_PATH)"; \
		echo "Removed $(GUI_BIN_PATH)"; \
	fi
ifneq ($(UNAME_S),Darwin)
	@rm -f \
		"$(XDG_DATA_DIR)/applications/sekrets-gui.desktop" \
		"$(XDG_DATA_DIR)/icons/hicolor/scalable/apps/sekrets-gui.svg" \
		"$(XDG_DATA_DIR)/icons/hicolor/64x64/apps/sekrets-gui.png" \
		"$(XDG_DATA_DIR)/icons/hicolor/256x256/apps/sekrets-gui.png" \
		"$(XDG_DATA_DIR)/icons/hicolor/512x512/apps/sekrets-gui.png"
	@if command -v update-desktop-database >/dev/null 2>&1; then \
		update-desktop-database -q "$(XDG_DATA_DIR)/applications" >/dev/null 2>&1 || true; \
	fi
	@if command -v gtk-update-icon-cache >/dev/null 2>&1; then \
		gtk-update-icon-cache -q -f -t "$(XDG_DATA_DIR)/icons/hicolor" >/dev/null 2>&1 || true; \
	fi
endif
	@if [ "$(UNAME_S)" = "Darwin" ]; then \
		printf "Do you want to remove saved data in %s? [y/N]: " "$(DATA_DIR)"; \
	else \
		printf "Do you want to remove saved data in %s and %s? [y/N]: " "$(DATA_DIR)" "$(CONFIG_DIR)"; \
	fi; \
	if read -r confirm; then \
		case "$$confirm" in \
			y|Y|yes|YES) \
				rm -rf "$(DATA_DIR)" "$(CONFIG_DIR)"; \
				echo "Removed saved data"; \
				;; \
			*) \
				echo "Saved data kept for future use"; \
				;; \
		esac; \
	else \
		echo ""; \
		echo "Saved data kept for future use"; \
	fi

# Clean up build artifacts only (NEVER delete user vault or config data)
clean:
	cargo clean
	@echo "Cleaned build artifacts (user vault data preserved)"

gen-cov:
	cargo tarpaulin --workspace --tests --all-targets --out html --output-dir ./coverage -- --test-threads=4 --nocapture

migrate:
	cargo run -p sekrets-cli --locked -- migrate

build-android-ffi:
	./scripts/build-android-uniffi.sh

build-ios-ffi:
	./scripts/build-ios-xcframework.sh

install-deb: build
	cargo deb -p sekrets-cli --no-build
	@deb=$$(ls -t target/debian/sekrets_*.deb | head -n 1); \
	if [ -z "$$deb" ]; then echo "No CLI .deb found in target/debian/" >&2; exit 1; fi; \
	sudo apt install -y ./"$$deb"

install-deb-gui: build
	cargo deb -p sekrets-gui --no-build
	@deb=$$(ls -t target/debian/sekrets-gui_*.deb | head -n 1); \
	if [ -z "$$deb" ]; then echo "No GUI .deb found in target/debian/" >&2; exit 1; fi; \
	sudo apt install -y ./"$$deb"

install-debs: build
	cargo deb -p sekrets-cli --no-build
	cargo deb -p sekrets-gui --no-build
	@cli_deb=$$(ls -t target/debian/sekrets_*.deb | head -n 1); \
	gui_deb=$$(ls -t target/debian/sekrets-gui_*.deb | head -n 1); \
	if [ -z "$$cli_deb" ] || [ -z "$$gui_deb" ]; then \
		echo "Missing .deb package(s) in target/debian/" >&2; \
		exit 1; \
	fi; \
	sudo apt install -y ./"$$cli_deb" ./"$$gui_deb"

clippy:
	cargo clippy --workspace --all-targets --all-features --locked -- -D warnings

fmt_check:
	cargo fmt --all -- --check

lint: clippy fmt_check

.PHONY: all help build test install install-linux bundle-macos dmg-macos uninstall clean gen-cov migrate build-android-ffi build-ios-ffi install-deb install-deb-gui install-debs clippy fmt_check lint
