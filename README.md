# TushareValidator

Tushare 中转站可用性验证工具（桌面 GUI 版）。

双击 `TushareValidator.exe` 即弹出原生窗口，窗口内嵌 WebView 渲染 Vue 页面，**不会打开浏览器**。在界面内填写 URL 与 Token，点击「验证」即可向后端代理发起 `daily` 接口请求，并展示格式化后的返回结果。历史记录保存在本地（localStorage），可一键清除。

---

## 功能

- 内嵌 GUI：Rust 原生窗口 + WebView2 渲染 Vue 单页，无外部浏览器窗口。
- 可用性验证：向后端代理发送 `daily`（limit=10）请求，解析 HTTP 状态与接口 `code` 字段，给出成功/失败判定与返回体。
- 本地历史记录：最近 5 条验证记录（URL / Token 片段 / 时间 / 成功与否），下拉选择可回填表单；支持「清除」一键清空。
- 单文件分发：前端 HTML/JS、窗口图标均编译进 exe，分发时只需一个 exe（依赖系统 WebView2 运行时）。

---

## 技术栈

| 层 | 技术 |
| --- | --- |
| 后端（进程内） | Rust + axum 0.7 + tokio + reqwest |
| 前端（内嵌） | Vue 3（CDN，打包进 exe） |
| GUI / 渲染 | wry 0.30（WebView2） |
| 图标嵌入 | embed-resource 2 + image 0.25 |
| 打包 | Cargo release（LTO + strip + panic=abort） |

> 进程内 axum 服务监听 `127.0.0.1:18888`，仅本地回环，无需开放防火墙。WebView2 用户数据目录重定向到 `%LOCALAPPDATA%\TushareValidator`，保持 exe 所在目录干净。

---

## 环境要求

- **操作系统**：Windows 10 / 11（x64）。
- **Rust 工具链**：`stable-x86_64-pc-windows-msvc`（本工程强制 MSVC 目标，因 WebView2 依赖）。
  ```bash
  rustup target add x86_64-pc-windows-msvc
  ```
- **WebView2 运行时**：Windows 10/11 通常已自带。若目标机器缺失，请从微软官网安装「WebView2 Runtime (Evergreen)」。

---

## 编译

在项目根目录 `tushare_validator_web/` 下执行：

```bash
# 调试版（带控制台，便于排错）
cargo build

# 发布版（优化体积、去调试符号、GUI 子系统，双击无黑框）
cargo build --release
```

> 首次编译会完整构建全部依赖，耗时较长（数分钟）；之后增量编译很快。

### 编译产物

| 版本 | 输出路径 |
| --- | --- |
| 调试 | `target/debug/TushareValidator.exe` |
| 发布 | `target/release/TushareValidator.exe` |

发布版已启用 `#![windows_subsystem = "windows"]`，双击运行**不会**弹出 cmd 黑框。

### 资源与构建脚本

- `resources/app.ico` + `resources/icon.rc`：经 `build.rs` 通过 `embed-resource` 在编译期嵌入 exe，作为 Windows 程序图标。
- `src/app.png`：经 `include_bytes!` 嵌入，用作窗口标题栏 / 任务栏图标。
- `src/index.html`：Vue 页面，经 `include_str!` 嵌入，构建时无需单独部署前端文件。

---

## 部署 / 使用

1. 将编译出的 `TushareValidator.exe` 拷贝到目标 Windows 机器任意目录。
2. 双击运行。无需配置文件、无需额外前端资源、无需安装服务。
3. 填写后端代理的 URL（如 `http://<host>:<port>/dataapi`）与 Token，点击「验证」。
4. 结果区显示格式化 JSON；底部「历史记录」下拉框可回填以往记录，右侧「清除」按钮可删除全部本地历史。

> 历史记录仅存于浏览器 WebView 的 localStorage（按 exe 的 WebView2 数据目录隔离），不上传任何服务器。

---

## 目录结构

```
tushare_validator_web/
├── Cargo.toml          # 包定义、依赖、release 优化配置
├── build.rs            # 编译期嵌入图标资源（embed-resource）
├── resources/
│   ├── app.ico         # 程序图标
│   └── icon.rc         # 资源描述
└── src/
    ├── main.rs         # 入口：启动 axum、创建窗口与 WebView
    ├── index.html      # Vue 前端页面（内嵌）
    └── app.png         # 窗口图标（内嵌）
```

---

## 常见问题

- **双击无反应 / 闪退**：确认目标机已安装 WebView2 Runtime；检查 `18888` 端口是否被本机其他程序占用（占用会导致绑定失败）。
- **程序图标不显示**：确认 `build.rs` 与 `resources/app.ico` 在编译时存在，重新 `cargo build --release`。
- **历史记录不生效**：历史存于当前用户 WebView2 数据目录（`%LOCALAPPDATA%\TushareValidator`），清除浏览器数据会一并清除；点「清除」按钮可主动清空。

---

## 版本

当前版本 `1.1.0`（见 `Cargo.toml`）。
