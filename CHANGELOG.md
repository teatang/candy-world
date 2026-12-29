# 更新日志 (CHANGELOG)

本文件由 `release-it` 自动维护，记录 **Candy World（糖果世界）** 的全部版本变更。


## [0.2.5](https://github.com/teatang/candy-world/compare/v0.2.4...v0.2.5) (2026-12-29)

## [0.2.4](https://github.com/teatang/candy-world/compare/v0.2.3...v0.2.4) (2026-12-29)

## [0.2.3](https://github.com/teatang/candy-world/compare/v0.2.2...v0.2.3) (2026-12-29)

## [0.2.2](https://github.com/teatang/candy-world/compare/v0.2.1...v0.2.2) (2026-12-29)

## [0.2.1](https://github.com/teatang/candy-world/compare/v0.2.0...v0.2.1) (2026-12-28)

### Bug Fixes

* remove keyring ([94d7c19](https://github.com/teatang/candy-world/commit/94d7c198096c4933f1b263a786435a1814631ac8))

## 0.2.0 (2026-12-28)

### Features

* first ([c870e3f](https://github.com/teatang/candy-world/commit/c870e3ffb9f7c3cab15f14dd8b0426d222ade62c))

## 0.1.0 (2026-12-28)

### 新特性 (Features)

- 初始化 **Candy World（糖果世界）** Rust Tauri v2 + Vue 3 桌面应用架构
- 集成纯 Rust 无头 3D 多面体建模引擎 **Sculta**（进程内调用 `sculta-core` 与 `sculta-lang`）
- 实现闭环 AI 建模 Agent（支持 `eval_sculta`、`inspect_model`、`render_preview`、`rollback_version`、`export_model`）
- 支持 OpenAI 兼容协议、Anthropic Claude Messages API 与 Google Gemini API，API Key 存储于系统钥匙串
- 集成 TresJS 实时 3D 交互预览（支持 GLB 加载、轨道控制、网格、线框、光照预设与几何指标 HUD）
- 支持多格式导出：GLB、GLTF、OBJ、STL、3MF、PLY、STEP
- 内置亮色 / 暗色 / 跟随系统主题切换与中英文（`zh-CN` / `en-US`）国际化
- 提供 SQLite 本地持久化与版本快照回溯、糖果主题 Sculta-Pipe 示例模板
- 添加 GPL-3.0-or-later 开源协议、`Makefile`、`release-it` 与跨平台 GitHub Actions 工作流
