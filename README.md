# Candy World（糖果世界）

> 基于 **Rust Tauri v2** 与 **Sculta**（纯 Rust 无头 3D 多面体建模引擎）构建的跨平台 AI Agent 3D 建模桌面应用。

[![License: GPL-3.0-or-later](https://img.shields.io/badge/License-GPL--3.0--or--later-blue.svg)](./LICENSE)
[![Tauri v2](https://img.shields.io/badge/Tauri-v2-24C8DB.svg)](https://v2.tauri.app/)
[![Vue 3](https://img.shields.io/badge/Vue-3.5-42b883.svg)](https://vuejs.org/)
[![Sculta](https://img.shields.io/badge/Engine-Sculta-ff6b9d.svg)](https://github.com/wrong-nebula/sculta)

## ✨ 核心特性

- **进程内 Sculta 3D 建模引擎**：直接集成纯 Rust 编写的 `sculta-core` 与 `sculta-lang`（锁定 commit，零 Blender 依赖、零 GPU 要求），原生支持声明式 **Sculta-Pipe** 建模语法、严格水密流形校验、CSG 布尔运算与参数化特征。
- **闭环 AI 建模 Agent**：后端内置 Tool-Calling 工作流（`eval_sculta` / `inspect_model` / `render_preview` / `rollback_version`），支持出错自动修正重试、超时保护、主动取消，以及通过 Tauri Event 实时流式推送执行步骤。
- **可选多模态视觉自检**：在支持 Vision 的模型上开启开关后，Agent 可调用 Sculta 内置零 GPU 渲染器生成 2×2 多视角 PNG 并回传审查造型比例与细节。
- **多平台 LLM 统一适配**：
  - OpenAI 兼容协议（覆盖 OpenAI、DeepSeek、通义千问 DashScope、智谱 GLM、Moonshot Kimi、硅基流动、Ollama / LM Studio 本地模型及任意自定义 Base URL）
  - Anthropic Claude Messages API
  - Google Gemini API
  - API Key 通过系统安全钥匙串（`keyring`：macOS Keychain / Windows Credential Manager / Linux Secret Service）存储，绝不以明文写入 SQLite 或日志。
- **TresJS 实时 3D 预览**：基于 `@tresjs/core`、`@tresjs/cientos` 与 Three.js 实时加载 GLB，支持轨道缩放、网格开关、线框模式、自动旋转、三套光照预设（糖果 / 影棚 / 夜幕）、视角重置与实时几何指标 HUD。
- **常用 3D 格式导出**：支持一键导出为 **`GLB`、`GLTF`、`STL`、`3MF`、`OBJ`、`PLY`、`STEP`**。
- **美观的 Candy World 主题 UI**：采用 Vue 3.5 + TypeScript + `vue-router` + `pinia` + `shadcn-vue` 风格组件（`reka-ui`）+ Tailwind CSS v4，支持日间（奶油白）/ 夜间（深空曜紫）/ 跟随系统三态切换，以及中英文（`zh-CN` / `en-US`）即时国际化。
- **本地持久化与版本快照**：使用内嵌 SQLite（`rusqlite` bundled）+ 本地 GLB 缓存保存项目、对话记录、Agent 步骤与不可变版本快照，支持一键预览与回滚历史版本。
- **开箱即用示例模板**：内置“糖霜甜甜圈”、“几何糖果盒”、“积木糖果城堡”、“机械糖果齿轮” 4 个糖果主题模板，无需配置 API Key 即可立即体验建模、预览与导出。

## 🏗 架构与目录结构

```text
candy-world/
├── .github/workflows/release.yml   # Win / Mac / Linux × x64 / arm64 构建发布矩阵
├── .release-it.json                # release-it 语义化发布配置
├── scripts/sync-version.mjs        # 自动同步 package.json / Cargo.toml / tauri.conf.json 版本号
├── Makefile                        # 前后端统一管理指令
├── LICENSE                         # GPL-3.0-or-later（与 Sculta 协议完全兼容）
├── src/                            # 前端 Vue 3 + TypeScript + TresJS + Tailwind v4
│   ├── components/
│   │   ├── layout/AppHeader.vue    # 顶部导航、主题与语言切换
│   │   ├── studio/                 # AI 对话、Sculta-Pipe 编辑器、版本时间线、导出弹窗
│   │   ├── ui/                     # shadcn-vue 风格基础组件
│   │   └── viewer/ModelViewer.vue  # TresJS 3D 实时预览视口
│   ├── lib/                        # Tauri IPC 封装、导出格式元数据、表单校验工具
│   ├── locales/                    # 中英文 i18n 词典
│   ├── router/                     # Hash 路由（/studio, /gallery, /settings）
│   ├── stores/                     # Pinia 状态管理（theme / projects / agent / settings）
│   ├── views/                      # StudioView / GalleryView / SettingsView
│   └── __tests__/                  # Vitest 前端单元测试
└── src-tauri/                      # 后端 Rust Tauri v2
    ├── Cargo.toml                  # 锁定 Sculta git commit、Tauri v2 与内嵌 SQLite
    ├── tauri.conf.json             # 目标包：msi / dmg / app / appimage / deb / rpm
    └── src/
        ├── agent.rs                # 闭环 AI Agent 编排器
        ├── commands.rs             # Tauri IPC 命令处理器
        ├── db.rs                   # SQLite 本地持久化层
        ├── error.rs                # 统一错误类型
        ├── keyring_store.rs        # 操作系统钥匙串封装
        ├── llm.rs                  # OpenAI 兼容 / Anthropic / Gemini 协议适配器
        ├── models.rs               # 前后端共享领域结构体
        ├── sculta_engine.rs        # Sculta 建模、指标汇总、多格式导出与 PNG 渲染
        └── templates.rs            # 内置糖果主题 Sculta-Pipe 模板
```

## 🚀 环境要求

- **Node.js** `>= 22` 与 **pnpm** `>= 10`
- **Rust** `>= 1.82`（推荐 latest stable）
- **Linux 额外依赖**：`libwebkit2gtk-4.1-dev`、`libappindicator3-dev`、`librsvg2-dev`、`patchelf`、`libssl-dev`、`libsecret-1-dev`、`rpm`（构建 RPM 包时需要）

## 🛠 常用 Makefile 指令

| 命令 | 说明 |
| --- | --- |
| `make help` | 查看全部可用指令 |
| `make install` | 通过 `pnpm` 安装前端依赖 |
| `make dev` | 启动 Tauri 桌面端开发模式（含前后端热重载） |
| `make web-dev` | 仅启动前端 Vite 开发服务器 |
| `make build` | 构建当前宿主机对应的 Tauri 安装包 |
| `make web-build` | 运行 `vue-tsc` 类型检查并构建前端静态产物 |
| `make test` | 运行前端 Vitest + 后端 Cargo Test 全部单元测试 |
| `make test-fe` | 仅运行前端 TypeScript / Vue 单元测试 |
| `make test-be` | 仅运行后端 Rust 单元测试 |
| `make typecheck` | 运行前端 TypeScript 类型检查 |
| `make check` | 运行前端类型检查与后端 `cargo check` |
| `make fmt` / `make fmt-check` | 格式化或检查 Rust 代码格式 |
| `make sync-version` | 手动同步 `package.json`、`Cargo.toml`、`tauri.conf.json` 版本号 |
| `make release-dry` | 预演 `release-it` 发布流程 |
| `make release` | 执行 `release-it` 正式发布（交互选择 `patch` / `minor` / `major` 版本，同步更新版本号、`CHANGELOG.md` 与 git tag） |
| `make build-msi` | 构建 Windows `.msi` 安装包 |
| `make build-dmg` | 构建 macOS `.dmg` 镜像 |
| `make build-app` | 构建 macOS `.app` 应用包 |
| `make build-appimage` | 构建 Linux `.AppImage` 包 |
| `make build-deb` | 构建 Linux `.deb` 包 |
| `make build-rpm` | 构建 Linux `.rpm` 包 |
| `make clean` | 清理 `dist`、`coverage` 与 `src-tauri/target` |

## 📦 跨平台打包与发布

`src-tauri/tauri.conf.json` 已配置全部目标格式：

```json
"targets": ["msi", "dmg", "app", "appimage", "deb", "rpm"]
```

通过推送 `v*` 标签（建议使用 `make release` 由 `release-it` 自动完成版本号同步、`CHANGELOG.md` 生成与打标），GitHub Actions 工作流（[`.github/workflows/release.yml`](./.github/workflows/release.yml)）会自动构建、统一重命名并上传以下 6 个平台/架构的安装包：

- **统一命名格式**：`Candy World_<版本号>_<平台>_<cpu架构>.<扩展名>`（由 [scripts/rename-release-assets.mjs](./scripts/rename-release-assets.mjs) 处理，例如 `Candy World_0.2.0_macos_arm64.dmg`、`Candy World_0.2.0_windows_x64.msi`、`Candy World_0.2.0_linux_x64.AppImage`）
- **macOS**：`aarch64-apple-darwin` (ARM64)、`x86_64-apple-darwin` (x64) — `dmg` / `app.tar.gz`
- **Windows**：`x86_64-pc-windows-msvc` (x64)、`aarch64-pc-windows-msvc` (ARM64) — `msi`
- **Linux**：`x86_64-unknown-linux-gnu` (x64)、`aarch64-unknown-linux-gnu` (ARM64) — `AppImage` / `deb` / `rpm`

## ⚙️ LLM 配置指南

打开应用后进入 **系统设置 → LLM 模型平台配置 → 添加模型配置**，可直接使用快捷预设一键填充：

- **OpenAI**：`https://api.openai.com/v1`（`gpt-4o`，支持 Vision）
- **DeepSeek**：`https://api.deepseek.com/v1`（`deepseek-chat`）
- **通义千问 DashScope**：`https://dashscope.aliyuncs.com/compatible-mode/v1`（`qwen-plus`）
- **硅基流动 SiliconFlow**：`https://api.siliconflow.cn/v1`（`Qwen/Qwen2.5-72B-Instruct`）
- **智谱 GLM**：`https://open.bigmodel.cn/api/paas/v4`（`glm-4-plus`）
- **Moonshot Kimi**：`https://api.moonshot.cn/v1`（`moonshot-v1-32k`）
- **Anthropic Claude**：`https://api.anthropic.com`（`claude-3-7-sonnet-latest`，支持 Vision）
- **Google Gemini**：`https://generativelanguage.googleapis.com/v1beta`（`gemini-2.5-pro`，支持 Vision）
- **Ollama（本地）**：`http://localhost:11434/v1`（可留空 API Key）

保存后点击 **测试连接** 即可验证连通性。

## 🧪 单元测试

- **前端（Vitest）**：覆盖主题三态切换、表单与预设校验、导出格式与命名、Pinia 项目与版本快照状态、Agent 与设置 store 以及中英文 i18n 键完整性检查。
- **后端（Cargo Test）**：覆盖 Sculta 脚本建模/流形检查/全格式导出/多视角 PNG 渲染/全部内置模板校验、SQLite 持久化与级联删除、LLM 三大协议 URL 构造与 Tool Calling 响应解析、Agent 工具列表与系统提示词构造、错误序列化与模板元数据。

```bash
make test
```

## 📄 开源协议

本项目采用 **[GPL-3.0-or-later](./LICENSE)** 开源协议，与底层核心建模引擎 **[Sculta](https://github.com/wrong-nebula/sculta)**（`GPL-3.0-or-later`）完全兼容。
