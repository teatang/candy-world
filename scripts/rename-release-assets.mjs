/**
 * Release 安装包重命名与归集脚本
 * 将 Tauri 各平台 bundler 生成的默认安装包统一重命名为：
 *   Candy World_<版本号>_<平台>_<cpu架构>.<扩展名>
 *
 * 示例：
 *   Candy World_0.2.0_macos_arm64.dmg
 *   Candy World_0.2.0_macos_arm64.app.tar.gz
 *   Candy World_0.2.0_windows_x64.msi
 *   Candy World_0.2.0_linux_x64.AppImage
 *   Candy World_0.2.0_linux_x64.deb
 *   Candy World_0.2.0_linux_x64.rpm
 */
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { fileURLToPath } from 'node:url'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const rootDir = path.resolve(__dirname, '..')

/** Rust target triple 到 (平台, CPU 架构) 的显式映射 */
export const TARGET_MAP = {
  'aarch64-apple-darwin': { platform: 'macos', arch: 'arm64' },
  'x86_64-apple-darwin': { platform: 'macos', arch: 'x64' },
  'x86_64-pc-windows-msvc': { platform: 'windows', arch: 'x64' },
  'aarch64-pc-windows-msvc': { platform: 'windows', arch: 'arm64' },
  'x86_64-unknown-linux-gnu': { platform: 'linux', arch: 'x64' },
  'aarch64-unknown-linux-gnu': { platform: 'linux', arch: 'arm64' },
}

/**
 * 解析命令行参数：--target <triple> [--bundle-dir <dir>] [--out-dir <dir>] [--version <ver>]
 */
function parseArgs(argv) {
  const args = {}
  for (let i = 0; i < argv.length; i += 1) {
    const key = argv[i]
    const value = argv[i + 1]
    if (key === '--target' && value) {
      args.target = value
      i += 1
    } else if (key === '--bundle-dir' && value) {
      args.bundleDir = path.resolve(value)
      i += 1
    } else if (key === '--out-dir' && value) {
      args.outDir = path.resolve(value)
      i += 1
    } else if (key === '--version' && value) {
      args.version = value
      i += 1
    }
  }
  return args
}

/**
 * 构造统一规范的发布包文件名
 */
export function buildReleaseAssetName({ version, platform, arch, ext }) {
  return `Candy World_${version}_${platform}_${arch}.${ext}`
}

/**
 * 在指定目录中查找符合后缀（不区分大小写）的条目
 */
function findMatchingEntries(dir, predicate) {
  if (!fs.existsSync(dir)) return []
  return fs
    .readdirSync(dir, { withFileTypes: true })
    .filter((entry) => predicate(entry))
    .map((entry) => path.join(dir, entry.name))
}

/**
 * 执行安装包收集与重命名
 */
export function collectAndRenameAssets({ target, bundleDir, outDir, version }) {
  const targetInfo = TARGET_MAP[target]
  if (!targetInfo) {
    throw new Error(`不支持的 target: ${target}，可选值: ${Object.keys(TARGET_MAP).join(', ')}`)
  }

  const { platform, arch } = targetInfo
  const effectiveBundleDir =
    bundleDir || path.join(rootDir, 'src-tauri', 'target', target, 'release', 'bundle')
  const effectiveOutDir = outDir || path.join(rootDir, 'dist-release')

  if (!fs.existsSync(effectiveBundleDir)) {
    throw new Error(`未找到 Tauri 打包产物目录: ${effectiveBundleDir}`)
  }

  fs.rmSync(effectiveOutDir, { recursive: true, force: true })
  fs.mkdirSync(effectiveOutDir, { recursive: true })

  const results = []

  // 单文件安装包规则（目录名 -> 扩展名匹配 -> 输出扩展名）
  const fileRules = [
    { subDir: 'dmg', match: (n) => n.toLowerCase().endsWith('.dmg'), ext: 'dmg' },
    { subDir: 'msi', match: (n) => n.toLowerCase().endsWith('.msi'), ext: 'msi' },
    { subDir: 'appimage', match: (n) => n.toLowerCase().endsWith('.appimage'), ext: 'AppImage' },
    { subDir: 'deb', match: (n) => n.toLowerCase().endsWith('.deb'), ext: 'deb' },
    { subDir: 'rpm', match: (n) => n.toLowerCase().endsWith('.rpm'), ext: 'rpm' },
  ]

  for (const rule of fileRules) {
    const matches = findMatchingEntries(
      path.join(effectiveBundleDir, rule.subDir),
      (entry) => entry.isFile() && rule.match(entry.name),
    )
    if (matches.length === 0) continue

    const src = matches[0]
    const destName = buildReleaseAssetName({ version, platform, arch, ext: rule.ext })
    const dest = path.join(effectiveOutDir, destName)
    fs.copyFileSync(src, dest)
    results.push({ src, dest })
  }

  // macOS .app 是目录包，压缩为 .app.tar.gz 并保留符号链接与可执行权限
  const appMatches = findMatchingEntries(
    path.join(effectiveBundleDir, 'macos'),
    (entry) => entry.isDirectory() && entry.name.toLowerCase().endsWith('.app'),
  )
  if (appMatches.length > 0) {
    const appDir = appMatches[0]
    const destName = buildReleaseAssetName({ version, platform, arch, ext: 'app.tar.gz' })
    const dest = path.join(effectiveOutDir, destName)
    execFileSync('tar', ['-czf', dest, '-C', path.dirname(appDir), path.basename(appDir)])
    results.push({ src: appDir, dest })
  }

  if (results.length === 0) {
    throw new Error(`在 ${effectiveBundleDir} 中未找到任何可收集的安装包`)
  }

  return results
}

function main() {
  const args = parseArgs(process.argv.slice(2))
  if (!args.target) {
    console.error('用法: node scripts/rename-release-assets.mjs --target <rust-target> [--bundle-dir <dir>] [--out-dir <dir>] [--version <ver>]')
    process.exit(1)
  }

  const tauriConfPath = path.join(rootDir, 'src-tauri', 'tauri.conf.json')
  const tauriConf = JSON.parse(fs.readFileSync(tauriConfPath, 'utf8'))
  const version = args.version || tauriConf.version

  const collected = collectAndRenameAssets({
    target: args.target,
    bundleDir: args.bundleDir,
    outDir: args.outDir,
    version,
  })

  for (const item of collected) {
    console.log(`[rename-release-assets] ${item.src} -> ${item.dest}`)
  }
}

const isDirectRun =
  process.argv[1] && path.resolve(process.argv[1]) === fileURLToPath(import.meta.url)
if (isDirectRun) {
  main()
}
