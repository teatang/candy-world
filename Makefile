# Candy World（糖果世界）Makefile
# 统一管理前端 (pnpm/Vue/TypeScript) 与后端 (Rust/Tauri/Sculta) 开发、测试、构建与发布命令

SHELL := /bin/sh
PNPM  := pnpm
CARGO := cargo

.PHONY: help install dev web-dev build web-build test test-fe test-be \
        typecheck check fmt fmt-check clean release release-dry sync-version \
        build-msi build-dmg build-app build-appimage build-deb build-rpm

help: ## 显示所有可用命令
	@grep -E '^[a-zA-Z0-9_-]+:.*?## .*$$' $(MAKEFILE_LIST) | \
		awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-18s\033[0m %s\n", $$1, $$2}'

install: ## 安装前端依赖
	$(PNPM) install

dev: ## 启动 Tauri 桌面端开发模式（含热重载）
	$(PNPM) tauri dev

web-dev: ## 仅启动前端 Vite 开发服务器
	$(PNPM) dev

build: ## 构建全平台默认 Tauri 安装包（按当前宿主机目标）
	$(PNPM) tauri build

web-build: ## 仅构建前端静态产物与类型检查
	$(PNPM) build

build-msi: ## 构建 Windows MSI 安装包
	$(PNPM) tauri build --bundles msi

build-dmg: ## 构建 macOS DMG 镜像
	$(PNPM) tauri build --bundles dmg

build-app: ## 构建 macOS .app 应用包
	$(PNPM) tauri build --bundles app

build-appimage: ## 构建 Linux AppImage 包
	$(PNPM) tauri build --bundles appimage

build-deb: ## 构建 Linux DEB 包
	$(PNPM) tauri build --bundles deb

build-rpm: ## 构建 Linux RPM 包
	$(PNPM) tauri build --bundles rpm

test: test-fe test-be ## 运行前后端全部单元测试

test-fe: ## 运行前端 TypeScript / Vue 单元测试 (Vitest)
	$(PNPM) test

test-be: ## 运行后端 Rust 单元测试 (Cargo Test)
	$(CARGO) test --manifest-path src-tauri/Cargo.toml

typecheck: ## 运行前端 TypeScript 类型检查 (vue-tsc)
	$(PNPM) typecheck

check: typecheck ## 运行前端类型检查与后端 Clippy 静态检查
	$(CARGO) check --manifest-path src-tauri/Cargo.toml

fmt: ## 格式化 Rust 代码
	$(CARGO) fmt --manifest-path src-tauri/Cargo.toml

fmt-check: ## 检查 Rust 代码格式
	$(CARGO) fmt --manifest-path src-tauri/Cargo.toml -- --check

sync-version: ## 将 package.json 版本同步到 Cargo.toml、Cargo.lock 与 tauri.conf.json
	$(PNPM) sync-version

release-dry: ## 预演 release-it 发布流程（不提交不打标）
	$(PNPM) release:dry

release: ## 执行 release-it 正式发布（更新版本、CHANGELOG 与 git tag）
	$(PNPM) release

clean: ## 清理前后端构建产物
	rm -rf dist coverage src-tauri/target
