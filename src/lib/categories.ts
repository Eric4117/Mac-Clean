import type { CategoryMeta } from "../types";

export function all_categories_meta(): CategoryMeta[] {
  return [
    { id: "system_cache", name: "系统缓存", group: "系统 & 日志", requires_sudo: false, risky: false },
    { id: "saved_state", name: "应用保存状态", group: "系统 & 日志", requires_sudo: false, risky: true, risk_note: "清理后 App 窗口位置和恢复状态将丢失" },
    { id: "junk_files", name: "垃圾文件 (.DS_Store)", group: "系统 & 日志", requires_sudo: false, risky: false },
    { id: "user_logs", name: "用户日志", group: "系统 & 日志", requires_sudo: false, risky: true, risk_note: "清理后历史排错日志将不可查" },
    { id: "system_logs", name: "系统日志", group: "系统 & 日志", requires_sudo: true, risky: true, risk_note: "系统排障历史将丢失，需管理员授权" },
    { id: "crash_reports", name: "崩溃报告", group: "系统 & 日志", requires_sudo: false, risky: false },
    { id: "tmp_files", name: "临时文件", group: "系统 & 日志", requires_sudo: true, risky: true, risk_note: "运行中程序可能正在使用 /tmp 下文件，需管理员授权" },
    { id: "app_cache", name: "应用缓存", group: "应用缓存", requires_sudo: false, risky: false },
    { id: "electron_apps", name: "Electron 应用缓存", group: "应用缓存", requires_sudo: false, risky: false },
    { id: "browser_chrome", name: "Chrome", group: "浏览器", requires_sudo: false, risky: false },
    { id: "browser_safari", name: "Safari", group: "浏览器", requires_sudo: false, risky: false },
    { id: "browser_firefox", name: "Firefox", group: "浏览器", requires_sudo: false, risky: false },
    { id: "browser_brave", name: "Brave", group: "浏览器", requires_sudo: false, risky: false },
    { id: "browser_arc", name: "Arc", group: "浏览器", requires_sudo: false, risky: false },
    { id: "browser_edge", name: "Edge", group: "浏览器", requires_sudo: false, risky: false },
    { id: "xcode", name: "Xcode", group: "Apple 开发工具", requires_sudo: false, risky: false },
    { id: "xcode_device_support", name: "Xcode 真机调试符号", group: "Apple 开发工具", requires_sudo: false, risky: true, risk_note: "删除后连接真机调试时需重新下载（每版本 2–6 GB）" },
    { id: "swift_pm", name: "Swift Package Manager", group: "Apple 开发工具", requires_sudo: false, risky: false },
    { id: "cocoapods", name: "CocoaPods", group: "Apple 开发工具", requires_sudo: false, risky: false },
    { id: "homebrew", name: "Homebrew", group: "包管理器", requires_sudo: false, risky: false },
    { id: "node_cache", name: "Node (npm/yarn/pnpm/bun)", group: "包管理器", requires_sudo: false, risky: false },
    { id: "python_cache", name: "Python (pip/conda/poetry)", group: "包管理器", requires_sudo: false, risky: true, risk_note: "~/.conda/pkgs 为 conda 已下载包体，删后重建环境需重新联网下载" },
    { id: "rust_cache", name: "Rust (Cargo)", group: "包管理器", requires_sudo: false, risky: false },
    { id: "java_cache", name: "Java (Gradle/Maven)", group: "包管理器", requires_sudo: false, risky: true, risk_note: "~/.m2/repository 为 Maven 本地仓库，删除后首次构建需重新下载全部依赖" },
    { id: "flutter_cache", name: "Flutter / Dart", group: "包管理器", requires_sudo: false, risky: true, risk_note: "~/.pub-cache 为 Dart 包总仓，删除后所有项目需重新 flutter pub get" },
    { id: "ruby_cache", name: "Ruby (Gems)", group: "包管理器", requires_sudo: false, risky: true, risk_note: "~/.gem 为已安装的 gem，删除后需要重新 gem install / bundle install" },
    { id: "vscode_cache", name: "VS Code / Cursor", group: "IDE", requires_sudo: false, risky: false },
    { id: "jetbrains_cache", name: "JetBrains IDEs", group: "IDE", requires_sudo: false, risky: false },
    { id: "dmg_files", name: "DMG 安装包", group: "其他", requires_sudo: false, risky: false },
    { id: "playwright", name: "Playwright 浏览器", group: "其他", requires_sudo: false, risky: false },
    { id: "huggingface", name: "HuggingFace 模型缓存", group: "其他", requires_sudo: false, risky: false },
  ];
}

export const RISKY_IDS = new Set(
  all_categories_meta().filter((c) => c.risky).map((c) => c.id)
);
