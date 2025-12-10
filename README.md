# Block Story 存档编辑器

一个基于 Tauri + Vue 3 的现代化存档编辑器，用于编辑 Block Story 游戏存档。

## ✨ 特性

- 🎮 **存档管理** - 扫描、加载、保存存档文件
- 🎯 **难度切换** - 支持创造、硬核、生存、故事四种模式
- 🏆 **成就编辑** - 修改成就进度（滑块+输入双重控制）
- ⏰ **每日任务重置** - 一键重置已完成的每日任务
- 🎨 **现代化 UI** - 渐变色彩、流畅动画、响应式布局
- 🔒 **安全加密** - AES-256-CBC 加密，与游戏完全兼容

## 🚀 快速开始

### 环境要求

- Node.js 18+
- Rust 1.70+
- pnpm (推荐) 或 npm

### 安装依赖

```bash
# 前端依赖
pnpm install

# 后端依赖（Cargo 自动处理）
```

### 开发模式

```bash
# 启动开发服务器（前端 + 后端）
pnpm tauri dev
```

这会打开一个桌面窗口，同时启动 Vite 开发服务器。

### 生产构建

```bash
# 构建应用
pnpm tauri build
```

生成的可执行文件位于 `src-tauri/target/release/`。

## 🎯 使用指南

### 1. 准备存档文件

将你的 `.chr` 存档文件放到以下位置：
```
BlockStory_SaveDunper/src-tauri/EncryptedFile/
```

游戏存档默认位置（Windows）：
```
%USERPROFILE%\AppData\LocalLow\Mindblocks\Block Story\characters\
```

### 2. 启动应用

```bash
pnpm tauri dev
```

### 3. 编辑数据

**加载存档：**
1. 点击左侧存档列表的"刷新"按钮
2. 双击要编辑的存档

**编辑成就：**
1. 点击左侧"成就编辑器"按钮
2. 拖动滑块或输入数值修改进度

**重置每日任务：**
1. 确保已加载存档
2. 点击顶部"重置每日任务"按钮

**保存修改：**
- 点击顶部"保存修改"按钮

⚠️ **建议先备份原存档！**

## 📁 项目结构

```
src/              # Vue 3 前端
src-tauri/        # Rust 后端
├── src/crypto/   # 加密模块
├── src/commands.rs  # Tauri 命令
└── EncryptedFile/   # 存档目录（将 .chr 文件放这里）
```

## 📚 文档

- [EDITOR_ARCHITECTURE.md](./EDITOR_ARCHITECTURE.md) - 架构设计
- [FRONTEND_PROGRESS.md](./FRONTEND_PROGRESS.md) - 前端进度
- [BACKEND_IMPLEMENTATION.md](./BACKEND_IMPLEMENTATION.md) - 后端实现

## 💡 技术栈

- **前端**: Vue 3 + Pinia + Element Plus
- **后端**: Rust + Tauri 2.x + AES-256

---

**开发者**: 本龙 🐉 | **版本**: 0.1.0 (Alpha)
