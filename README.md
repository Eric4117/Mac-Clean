# mac_clean

macOS Apple Silicon 系统缓存及日志清理工具，基于 Tauri 2 + React 19 + TypeScript 构建。

## 功能

扫描并清理 30 类系统垃圾文件：

**系统 & 日志**
- 系统缓存 (`~/Library/Caches`)
- 用户日志、系统日志、崩溃报告
- 应用保存状态、临时文件
- 垃圾文件 (`.DS_Store`, `__MACOSX`)

**应用缓存**
- 通用应用缓存
- Electron 应用缓存（Slack、Discord、Spotify 等）

**浏览器**
- Chrome、Safari、Firefox、Brave、Arc、Edge

**开发工具**
- Xcode DerivedData、SwiftPM、CocoaPods
- Homebrew、npm/yarn/pnpm/bun、pip/conda/poetry
- Cargo、Gradle/Maven、Flutter/Dart、Ruby Gems
- VS Code/Cursor、JetBrains IDEs
- Playwright、HuggingFace 模型缓存、DMG 安装包

## 安装

下载 [Releases](https://github.com/your-username/mac_clean/releases) 中的 `.dmg`，拖入 Applications。

## 使用

1. 点击「开始扫描」，应用并发扫描所有已安装工具的缓存目录
2. 扫描完成后查看每类的大小，勾选要清理的类别
3. 点击「清理所选」并在弹窗确认（操作不可撤销）
4. 查看释放的磁盘空间

## 安全

- 所有清理路径在执行前经过白名单校验，系统关键目录（`/System`、`/usr` 等）绝对不会被清理
- 需要 sudo 的目录（系统日志等）通过 macOS 原生授权窗口进行授权
- 直接删除文件（不移入废纸篓），操作不可恢复，清理前有确认弹窗

## 开发

**依赖：** Node.js 20+, Rust 1.75+, Xcode Command Line Tools

```bash
npm install
npm run tauri dev
```

## 构建

```bash
npm run tauri build -- --target aarch64-apple-darwin
```

构建产物在 `src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/`

## 技术栈

- [Tauri 2](https://tauri.app) — 跨平台桌面框架
- [React 19](https://react.dev) + [TypeScript 5](https://typescriptlang.org)
- [Zustand](https://zustand-demo.pmnd.rs) — 状态管理
- [Tailwind CSS 4](https://tailwindcss.com) + [Radix UI](https://radix-ui.com) — UI
- [Tokio](https://tokio.rs) + [walkdir](https://docs.rs/walkdir) — 并发文件扫描

## License

MIT
