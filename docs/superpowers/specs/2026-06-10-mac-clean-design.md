# mac_clean 设计规格

**日期：** 2026-06-10  
**技术栈：** Tauri 2.x + React 19 + TypeScript 5  
**平台：** macOS Apple Silicon (M 系列)  
**定位：** 开源系统缓存及日志清理工具

---

## 1. 目标

构建一个面向 macOS Apple Silicon 用户的系统垃圾清理应用，帮助用户快速发现并安全清理系统缓存、应用缓存、日志文件、崩溃报告、开发工具残留等占用磁盘空间的文件。

**成功标准：**
- 扫描完成后准确显示每类文件的可释放大小
- 用户勾选后一键清理，清理结果可验证
- 不误删系统关键文件，路径白名单保护

---

## 2. 技术架构

### 整体分层

```
Frontend (React)  ←→  Tauri IPC  ←→  Backend (Rust)
```

- **前端**：React 19 + TypeScript，Zustand 状态管理，Tailwind CSS 4 + Radix UI 组件库
- **IPC**：Tauri Commands（请求/响应）+ Tauri Events（扫描进度流式推送）
- **后端**：Rust，tokio 异步并发扫描，walkdir 目录遍历，osascript 实现 sudo 授权

### 项目结构

```
mac_clean/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs
│   │   ├── scanner.rs          # 并发扫描协调器，emit 进度事件
│   │   ├── cleaner.rs          # 执行清理，处理 sudo 授权
│   │   └── categories/
│   │       ├── mod.rs          # Category trait 定义
│   │       ├── system.rs       # 系统缓存 + 系统日志
│   │       ├── apps.rs         # 应用缓存
│   │       ├── logs.rs         # 用户日志 + 崩溃报告
│   │       ├── dev.rs          # Homebrew / npm / yarn / pnpm / Xcode
│   │       └── junk.rs         # .DS_Store / __MACOSX / Thumbs.db
│   └── Cargo.toml
├── src/
│   ├── components/
│   │   ├── CategoryCard.tsx    # 单类缓存卡片（扫描中/完成两态）
│   │   ├── ScanProgress.tsx    # 全局扫描进度条
│   │   ├── FileTree.tsx        # 可展开的文件/目录列表
│   │   ├── CleanButton.tsx     # 底部清理确认按钮
│   │   └── DiskOverview.tsx    # 磁盘使用环形图
│   ├── pages/
│   │   ├── Home.tsx            # 扫描入口页
│   │   └── Result.tsx          # 扫描结果 + 清理确认页
│   ├── store/
│   │   └── cleanStore.ts       # Zustand store：扫描状态、选中项、清理结果
│   └── lib/
│       └── tauri.ts            # invoke/listen 封装，类型安全
├── package.json
└── README.md
```

---

## 3. 清理类别

类别按分组展示，每类独立卡片，用户可逐类勾选。

### 3.1 系统 & 日志

| ID | 类别 | 路径 | 需要 sudo |
|----|------|------|-----------|
| `system_cache` | 系统缓存 | `~/Library/Caches`、`/Library/Caches` | `/Library` 需要 |
| `user_logs` | 用户日志 | `~/Library/Logs` | 否 |
| `system_logs` | 系统日志 | `/var/log`、`/private/var/log` | 是 |
| `crash_reports` | 崩溃报告 | `~/Library/Logs/DiagnosticReports` | 否 |
| `saved_state` | 应用保存状态 | `~/Library/Saved Application State` | 否 |
| `tmp_files` | 临时文件 | `/tmp`、`/private/var/tmp` | 是 |
| `junk_files` | 垃圾文件 | `.DS_Store`、`__MACOSX`、`Thumbs.db`（扫描用户目录） | 否 |

### 3.2 应用缓存

| ID | 类别 | 路径 | 需要 sudo |
|----|------|------|-----------|
| `app_cache` | 通用应用缓存 | `~/Library/Application Support/*/Cache*`、`~/Library/Containers/*/Data/Library/Caches` | 否 |
| `electron_apps` | Electron 应用缓存 | Slack、Discord、Spotify、Notion、Postman、Zoom、Teams 等的 `~/Library/Application Support/<App>/Cache` | 否 |

### 3.3 浏览器

| ID | 类别 | 路径 | 需要 sudo |
|----|------|------|-----------|
| `browser_chrome` | Chrome / Chromium | `~/Library/Caches/Google/Chrome`、`~/Library/Application Support/Google/Chrome/Default/Cache` | 否 |
| `browser_safari` | Safari | `~/Library/Caches/com.apple.Safari`、`~/Library/Safari/LocalStorage` | 否 |
| `browser_firefox` | Firefox | `~/Library/Caches/Firefox` | 否 |
| `browser_brave` | Brave | `~/Library/Caches/BraveSoftware/Brave-Browser` | 否 |
| `browser_arc` | Arc | `~/Library/Caches/Company/Arc` | 否 |
| `browser_edge` | Edge | `~/Library/Caches/Microsoft Edge` | 否 |

### 3.4 开发工具 — Apple

| ID | 类别 | 路径 | 需要 sudo |
|----|------|------|-----------|
| `xcode` | Xcode | `~/Library/Developer/Xcode/DerivedData`、`~/Library/Developer/Xcode/Archives`、`~/Library/Developer/CoreSimulator/Caches`、`~/Library/Developer/Xcode/iOS DeviceSupport` | 否 |
| `swift_pm` | Swift Package Manager | `~/Library/Caches/org.swift.swiftpm`、`~/.swiftpm` | 否 |
| `cocoapods` | CocoaPods | `~/.cocoapods/repos`、`~/Library/Caches/CocoaPods` | 否 |

### 3.5 开发工具 — 包管理器

| ID | 类别 | 路径 | 需要 sudo |
|----|------|------|-----------|
| `homebrew` | Homebrew | `$(brew --cache)`，`brew cleanup` 旧版本 | 否 |
| `node_cache` | Node（npm/yarn/pnpm/bun） | `~/.npm/_cacache`、`~/Library/Caches/Yarn`、`~/.pnpm-store`、`~/.bun/install/cache`、`~/.node-gyp` | 否 |
| `python_cache` | Python（pip/conda/poetry） | `~/Library/Caches/pip`、`~/Library/Caches/pypoetry`、`~/.conda/pkgs`、`~/.cache/uv` | 否 |
| `rust_cache` | Rust（Cargo） | `~/.cargo/registry/cache`、`~/.cargo/git/db` | 否 |
| `java_cache` | Java（Gradle/Maven） | `~/.gradle/caches`、`~/.gradle/daemon`、`~/.m2/repository` | 否 |
| `flutter_cache` | Flutter / Dart | `~/.pub-cache`、`~/.dart` | 否 |
| `ruby_cache` | Ruby（Gems） | `~/.gem` | 否 |

### 3.6 开发工具 — IDE

| ID | 类别 | 路径 | 需要 sudo |
|----|------|------|-----------|
| `vscode_cache` | VS Code / Cursor | `~/Library/Application Support/Code/Cache`、`~/Library/Application Support/Code/CachedData`、`~/Library/Application Support/Cursor/Cache` | 否 |
| `jetbrains_cache` | JetBrains IDEs | `~/Library/Caches/JetBrains`、`~/.cache/JetBrains` | 否 |

### 3.7 其他

| ID | 类别 | 路径 | 需要 sudo |
|----|------|------|-----------|
| `dmg_files` | 已挂载的 DMG 文件 | `~/Downloads/*.dmg` | 否 |
| `playwright` | Playwright 浏览器 | `~/Library/Caches/ms-playwright` | 否 |
| `huggingface` | HuggingFace 模型缓存 | `~/.cache/huggingface` | 否 |

---

## 4. 数据流

### 扫描流程

```
用户点击「开始扫描」
  → invoke("scan_all")
  → Rust: 对每个 category 并发 tokio::spawn
    → 每类扫描完成后 emit("scan_progress", { category_id, size_bytes, file_count })
  → 前端监听事件，实时更新各卡片状态
  → 所有 category 完成 → invoke 返回汇总结果
```

### 清理流程

```
用户勾选类别 → 点击「清理所选」
  → 弹出确认对话框（提示不可恢复）
  → invoke("clean_selected", { categories: [...] })
  → Rust: 分组处理
    → 无需 sudo 的类别：直接 std::fs::remove_dir_all / remove_file
    → 需要 sudo 的类别：osascript -e 'do shell script "rm -rf ..." with administrator privileges'
  → 返回 CleanResult { cleaned_size, errors: [] }
  → 前端展示释放空间动画
```

### Tauri Command / Event 接口

```typescript
// Commands
invoke("scan_all"): Promise<void>
invoke("clean_selected", { categories: string[] }): Promise<CleanResult>
invoke("get_disk_info"): Promise<DiskInfo>

// Events
listen("scan_progress", (e: { category_id: string, size_bytes: number, file_count: number }) => void)
listen("scan_complete", (e: ScanSummary) => void)
listen("clean_progress", (e: { category_id: string, done: boolean }) => void)
```

---

## 5. UI 设计

### 风格

仿 macOS 原生风格：毛玻璃背景（`backdrop-blur`）、系统色板（Tailwind 配置为 macOS 蓝/灰）、SF Pro 字体回退链。窗口尺寸固定 900×620，不可调整大小。

### 页面

**Home（扫描入口）**
- 顶部：应用图标 + 名称 + 磁盘使用概览（环形图，调用 `get_disk_info`）
- 中部：7 个分组区块，每组内卡片横向排列（可展开/折叠分组）；未检测到的类别（如未安装 Homebrew）自动隐藏
- 底部：大号「开始扫描」按钮（扫描中变为进度动画）

**Result（扫描结果）**
- CategoryCard 展示：类别名、图标、发现大小、文件数、复选框
- 点击卡片展开 FileTree（最多显示 50 条，超出折叠）
- 需要 sudo 的类别显示锁形图标
- 底部固定栏：「已选 X 项，共 X.X GB」+ 「清理所选」按钮

**清理完成**
- 数字滚动动画展示释放空间
- 「完成」按钮返回 Home

---

## 6. 错误处理 & 安全

- **目录不存在**：该类别标记为"未检测到"，不报错，卡片置灰
- **Homebrew/Xcode 未安装**：运行时检测（`which brew`），未安装则隐藏对应卡片
- **sudo 授权取消**：跳过需要 sudo 的文件，其余正常清理，最终报告中注明"已跳过"
- **路径白名单**：cleaner.rs 在执行前校验目标路径必须在预定义白名单内，禁止清理 `~`、`/` 等根路径
- **确认弹窗**：清理前明确告知用户操作不可逆，不移入废纸篓

---

## 7. 依赖版本

### Rust (Cargo.toml)

```toml
tauri = { version = "2", features = ["macos-private-api"] }
tokio = { version = "1", features = ["full"] }
walkdir = "2"
serde = { version = "1", features = ["derive"] }
serde_json = "1"
```

### Node (package.json)

```json
{
  "react": "^19",
  "typescript": "^5",
  "@tauri-apps/api": "^2",
  "zustand": "^5",
  "tailwindcss": "^4",
  "@radix-ui/react-checkbox": "latest",
  "@radix-ui/react-dialog": "latest",
  "@radix-ui/react-progress": "latest"
}
```

---

## 8. 开发里程碑

1. **Scaffold**：`create-tauri-app` 初始化，配置 Tailwind + Radix
2. **后端核心**：Category trait + 各类扫描逻辑 + 并发协调器
3. **IPC 层**：Commands + Events 定义及类型导出
4. **前端核心**：Zustand store + Home / Result 页面骨架
5. **UI 完善**：CategoryCard、FileTree、DiskOverview、动画
6. **sudo 清理**：osascript 集成，错误处理
7. **测试 & 打包**：aarch64-apple-darwin 构建，.dmg 制作
