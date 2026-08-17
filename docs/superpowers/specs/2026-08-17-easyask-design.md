# EasyAsk 设计文档

> 日期：2026-08-17
> 状态：已确认（用户逐节审阅通过）

## 1. 项目概述

小巧轻量的桌面小工具：嵌入 DeepSeek 网页版（chat.deepseek.com），通过全局快捷键快速呼出一个提问窗口，再按一次隐藏。本质是一个"带全局热键的迷你 DeepSeek 浏览器"，网页版所有功能（联网搜索、历史对话、图片上传）天然继承。

## 2. 技术选型

- **框架**：Tauri v2（Rust 宿主 + 系统 WebView2 渲染）
- **平台**：仅 Windows（Tauri 天然支持跨平台，本次只交付 Windows）
- **运行时**：Windows 11 自带 WebView2 运行时与 .NET 无关，无需额外安装

### 组件依赖

| 需求 | 组件 |
|------|------|
| 全局热键 | `tauri-plugin-global-shortcut` |
| 开机自启 | `tauri-plugin-autostart` |
| 托盘图标 | Tauri v2 内置 tray API |
| 窗口状态记忆 | `tauri-plugin-window-state` |
| 单实例 | `tauri-plugin-single-instance` |

## 3. 功能设计

### 3.1 连接方式

WebView 直接加载 `https://chat.deepseek.com`。cookie 持久化到 Tauri 用户数据目录，登录一次永久有效。

### 3.2 交互流程

- 全局快捷键（默认 `Ctrl+Alt+Q`，可自定义）呼出/隐藏窗口
- 呼出时：窗口显示 + 置顶 + 聚焦
- 隐藏时：窗口 hide（收进托盘），不退出
- 窗口关闭按钮：拦截 → 隐藏到托盘
- 退出仅通过托盘菜单"退出"

### 3.3 窗口

- 初始大小 720×560
- 可自由缩放
- 记住上次窗口大小与位置（`tauri-plugin-window-state`）
- 呼出时置顶

### 3.4 托盘

托盘菜单：
- 显示/隐藏窗口
- 开机自启开关（勾选状态）
- 退出

### 3.5 配置

配置文件位于系统标准配置目录（`%APPDATA%\<app-id>\config.json`）：
- 快捷键（默认 `Ctrl+Alt+Q`）
- 开机自启状态

## 4. 错误处理

| 场景 | 处理 |
|------|------|
| 断网 / 页面加载失败 | 窗口内显示错误页 + 重试按钮 |
| 重复启动 | 单实例：第二次启动只呼出已有窗口 |
| 热键冲突 | 用户可在配置中改键 |

## 5. 开发环境

1. Rust 工具链（rustup）
2. MSVC Build Tools（C++ 编译组件）
3. Node.js 20+
4. Windows 11 自带 WebView2 运行时

## 6. 交付与分发

- 产出 `easyask.exe` 安装包（Tauri bundle）
- 不签名（首次运行 SmartScreen 点"仍要运行"）
- 发布到 GitHub Release，自己使用
