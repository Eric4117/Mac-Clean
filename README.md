# mac_clean

> macOS 系统缓存及垃圾文件清理工具，适用于 Apple Silicon (M 系列)

基于 **Tauri 2 + React 19 + TypeScript** 构建，原生 macOS 风格 UI，扫描 30+ 类别、实时显示删除进度、安全可控。

---

## 功能

- **一键扫描**：并发扫描所有已安装工具的缓存目录，25 秒内完成
- **按类别选择**：每个类别展示大小，可展开查看具体路径，按需勾选
- **实时清理日志**：清理过程滚动显示正在删除的文件，不再卡顿
- **安全拦截**：系统关键目录（`/System`、`/usr` 等）绝对禁止清理
- **副作用提示**：有明显副作用的类别（如 Ruby Gems、Flutter pub-cache）标注警告，默认不勾选
- **磁盘空间动画**：清理完成后圆弧动画刷新已用/可用空间

### 清理类别（30+）

| 分组 | 类别 |
|------|------|
| 系统 & 日志 | 系统缓存、应用保存状态¹、用户/系统日志¹、崩溃报告、临时文件¹、.DS_Store |
| 应用缓存 | 通用应用缓存、Electron 应用缓存 |
| 浏览器 | Chrome、Safari、Firefox、Brave、Arc、Edge |
| Apple 开发 | Xcode DerivedData、真机调试符号¹、SwiftPM、CocoaPods |
| 包管理器 | Homebrew、npm/yarn/pnpm/bun、pip/conda/poetry¹、Cargo、Gradle/Maven¹、Flutter¹、Ruby Gems¹ |
| IDE | VS Code/Cursor、JetBrains |
| 其他 | DMG 安装包、Playwright 浏览器、HuggingFace 模型缓存 |

> ¹ 标有副作用，默认不勾选

---

## 截图

> *(添加截图)*

---

## 安装

从 [Releases](https://github.com/your-username/mac_clean/releases) 下载最新的 `.dmg`，拖入 Applications 即可。

---

## 使用

1. 启动应用，点击「开始扫描」
2. 扫描完成后查看各类别大小，点击展开查看具体路径
3. 勾选要清理的类别（副作用类别需手动勾选）
4. 点击「清理所选」并在弹窗确认（**操作不可撤销**）
5. 实时查看删除进度，完成后看到释放的磁盘空间

---

## 安全说明

- 路径白名单校验：仅允许清理 `$HOME`、`/var/log`、`/private/var/tmp` 等安全根目录
- 禁止清理列表：`/System`、`/usr`、`/bin`、`/sbin`、`/Applications` 等永不触碰
- 需要 sudo 的目录（系统日志、临时文件）通过 macOS 原生授权弹窗获取权限
- 直接删除，不移入废纸篓；操作前弹窗二次确认

---

## 开发

**依赖**

| 工具 | 版本 |
|------|------|
| Node.js | 20+ |
| Rust | 1.75+ |
| Xcode Command Line Tools | 最新 |

```bash
# 克隆
git clone https://github.com/your-username/mac_clean.git
cd mac_clean

# 安装前端依赖
npm install

# 开发模式（热重载）
npm run tauri dev
```

## 构建

```bash
npm run tauri build -- --target aarch64-apple-darwin
```

产物位于 `src-tauri/target/aarch64-apple-darwin/release/bundle/dmg/`

---

## 技术栈

| 层 | 技术 |
|----|------|
| 框架 | [Tauri 2](https://tauri.app) |
| 前端 | [React 19](https://react.dev) + [TypeScript 5](https://typescriptlang.org) |
| 状态 | [Zustand](https://zustand-demo.pmnd.rs) |
| UI | [Tailwind CSS 4](https://tailwindcss.com) + [Radix UI](https://radix-ui.com) |
| 后端 | Rust + [Tokio](https://tokio.rs)（异步并发） |
| 扫描 | 原生 `du`/`find` 命令，Semaphore 限并发 |

---

## 贡献

欢迎 PR！如需新增清理类别：

1. 在 `src-tauri/src/categories/` 对应文件实现 `Category` trait
2. 在 `all_categories()` 注册
3. 在 `src/lib/categories.ts` 的 `all_categories_meta()` 添加前端元数据

---

## License

[MIT](LICENSE)
