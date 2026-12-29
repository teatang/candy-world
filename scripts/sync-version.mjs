/**
 * 版本同步脚本：在 release-it 升级 package.json 版本号后，
 * 自动同步更新 src-tauri/Cargo.toml、src-tauri/Cargo.lock 与 src-tauri/tauri.conf.json 中的版本号，
 * 保证前端、Rust crate、锁文件与 Tauri 应用包版本完全一致。
 */
import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'

const __dirname = path.dirname(fileURLToPath(import.meta.url))
const rootDir = path.resolve(__dirname, '..')

const pkgPath = path.join(rootDir, 'package.json')
const cargoPath = path.join(rootDir, 'src-tauri', 'Cargo.toml')
const cargoLockPath = path.join(rootDir, 'src-tauri', 'Cargo.lock')
const tauriConfPath = path.join(rootDir, 'src-tauri', 'tauri.conf.json')

const cliVersion = process.argv[2]
const pkg = JSON.parse(fs.readFileSync(pkgPath, 'utf8'))
const nextVersion = cliVersion || pkg.version

if (!/^\d+\.\d+\.\d+(-[0-9A-Za-z.-]+)?$/.test(nextVersion)) {
  console.error(`[sync-version] 无效的语义化版本号: ${nextVersion}`)
  process.exit(1)
}

// 1. 更新 src-tauri/Cargo.toml 中 [package] 段落下的 version 字段
let crateName = 'candy-world'
if (fs.existsSync(cargoPath)) {
  const cargoRaw = fs.readFileSync(cargoPath, 'utf8')
  const nameMatch = cargoRaw.match(/\[package\][\s\S]*?^name\s*=\s*"([^"]+)"/m)
  if (nameMatch) {
    crateName = nameMatch[1]
  }
  const cargoUpdated = cargoRaw.replace(
    /(\[package\][\s\S]*?^version\s*=\s*")[^"]+(")/m,
    `$1${nextVersion}$2`,
  )
  fs.writeFileSync(cargoPath, cargoUpdated, 'utf8')
  console.log(`[sync-version] 已同步 src-tauri/Cargo.toml -> ${nextVersion}`)
}

// 2. 更新 src-tauri/Cargo.lock 中当前 crate 自身的 version 字段
if (fs.existsSync(cargoLockPath)) {
  const escapedName = crateName.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')
  const lockRaw = fs.readFileSync(cargoLockPath, 'utf8')
  const lockRegex = new RegExp(
    `(\\[\\[package\\]\\]\\r?\\nname = "${escapedName}"\\r?\\nversion = ")[^"]+(")`,
  )
  const lockUpdated = lockRaw.replace(lockRegex, `$1${nextVersion}$2`)
  if (lockUpdated !== lockRaw) {
    fs.writeFileSync(cargoLockPath, lockUpdated, 'utf8')
    console.log(`[sync-version] 已同步 src-tauri/Cargo.lock -> ${nextVersion}`)
  } else {
    console.log(`[sync-version] src-tauri/Cargo.lock 已是 ${nextVersion}（无需变更）`)
  }
}

// 3. 更新 src-tauri/tauri.conf.json 中的 version 字段
if (fs.existsSync(tauriConfPath)) {
  const tauriConf = JSON.parse(fs.readFileSync(tauriConfPath, 'utf8'))
  tauriConf.version = nextVersion
  fs.writeFileSync(tauriConfPath, `${JSON.stringify(tauriConf, null, 2)}\n`, 'utf8')
  console.log(`[sync-version] 已同步 src-tauri/tauri.conf.json -> ${nextVersion}`)
}
