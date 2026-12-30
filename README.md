# Vitesse-Tauri

一个基于 Tauri 2 + Rust + Vue 3 + Vite 的轻量跨平台桌面应用模板（[`bin-ran/vitesse-electron`](https://github.com/bin-ran/vitesse-electron) 的 Tauri 2 版本）。

## 技术栈

- [Tauri 2](https://v2.tauri.app/) - 基于系统 WebView 与 Rust 的轻量桌面框架
- [Vue 3](https://vuejs.org/) - 渐进式 JavaScript 框架
- [Vite](https://vite.dev/) - 下一代前端构建工具
- [TypeScript](https://www.typescriptlang.org/) - JavaScript 的超集
- [Pinia](https://pinia.vuejs.org/) - 状态管理
- [UnoCSS](https://unocss.dev/) - 原子化 CSS 引擎
- [Vue Router](https://router.vuejs.org/) - 基于文件系统的路由
- [VueUse](https://vueuse.org/) - Vue 组合式工具集

## 环境要求

- Node.js >= 20.0.0 || >= 22.0.0 || >= 24.0.0
- pnpm
- Rust stable 工具链及对应平台依赖（Windows 需 MSVC Build Tools）

## 快速开始

### 安装依赖

```bash
pnpm install
```

### 开发模式

```bash
# 启动 Tauri 桌面开发环境
pnpm tauri:dev

# 仅启动前端 Vite（无需 Rust）
pnpm dev
```

### 构建与测试

```bash
# 运行 Rust 单元测试
pnpm test

# 构建前端并打包为桌面安装包（输出到 src-tauri/target/release/bundle/）
pnpm tauri:build

# 仅执行前端类型检查与构建
pnpm build

# 代码格式化与 ESLint 检查
pnpm format
pnpm lint
```

## 项目结构

```
.
├── src-tauri/         # Tauri 2 Rust 后端与配置
│   ├── capabilities/  # 权限声明
│   ├── icons/         # 应用图标
│   ├── src/
│   │   ├── lib.rs     # IPC 命令与 Tauri Builder
│   │   └── main.rs    # 桌面入口
│   ├── build.rs
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/               # Vue 3 前端
│   ├── manager/       # Tauri invoke 封装
│   ├── pages/         # 文件路由页面
│   ├── router/        # 路由配置
│   ├── stores/        # Pinia 状态管理
│   ├── styles/        # 全局样式
│   ├── App.vue        # 根组件
│   └── main.ts        # 前端入口
├── dist/              # 前端构建输出
└── package.json       # 项目配置
```

## 功能特点

1. 🦀 Tauri 2 + Rust 轻量桌面壳（安装包小、常驻内存低）
2. ⚡️ Vite 快速热重载
3. 🎨 UnoCSS 原子化 CSS
4. 📦 TypeScript 前端类型检查 + Rust 单元测试
5. 🗂️ 基于文件系统的路由
6. 🍍 Pinia 状态管理
7. 🔧 开箱即用的 Vue DevTools
8. 🎯 图标自动导入 (Iconify)
9. 🎉 Canvas Confetti 效果支持

## 许可证

MIT
