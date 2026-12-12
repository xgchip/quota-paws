# 额度猫 · Quota Paws

一只猫对应一个 Codex 账号。把它拖到 Mac 桌面上，就能看到剩余额度、下次重置时间和即将到期的重置卡。

<p align="center">
  <img src="SRC/mac/docs/desktop.png" width="512" alt="额度猫双账号示例，一只猫显示单个窗口，另一只猫显示两个额度窗口">
</p>

图中为模拟数据。实际显示的圆环数量、时间和重置卡取决于各账号返回的数据。

## 从源码运行

已在 Apple Silicon Mac 上验证。准备好 Xcode 命令行工具、Node.js（本项目使用 24）、Rust stable，以及已用 ChatGPT 账号登录的 Codex CLI。可以先运行 `codex login status` 检查登录状态。

```sh
git clone https://github.com/xgchip/quota-paws.git
cd quota-paws/SRC/mac
export PATH="$HOME/.cargo/bin:$PATH"
npm ci
./build-mac.sh
open ../../额度猫.app
```

构建脚本在仓库根目录生成本机签名的 `额度猫.app`，未经 Apple 公证。重新构建前请退出已运行的额度猫。应用默认置顶，Dock 中不显示图标。

## 使用

- 按住猫头拖动。多只猫在同一窗口内，位置及置顶偏好保存在本机。
- 圆环直接显示剩余百分比和下一次重置的本地日期、时间。20% 及以下显示橙色，5% 及以下显示红色。
- 底部显示该账号的可用重置卡张数。未来 24 小时内到期的卡会显示临期提示。点圆环或卡片查看到期明细，再点一次返回。仅供查看，不会消耗重置卡。数量以接口的 availableCount 为准，缺失时显示暂无数据。明细可能只返回一部分。
- 右键或点右上角的三个点可以刷新、切换置顶或退出。刷新会重查全部账号。
- 启动时查询一次，运行期间约每 3 分钟重查。睡眠、App Nap 和网络超时可能推迟刷新。查询失败时保留当前运行期内该目录最后读到的数值并标注旧数据。没有设置登录自启、常驻服务、手机推送或网络共享。

## 如何区分不同的 Codex

运行环境需要已通过 ChatGPT 登录的 Codex CLI。程序优先使用 ChatGPT.app 或 Codex.app 内置 CLI，再尝试常用命令路径。每个目录单独启动一个短时 app-server 进程，按 CODEX_HOME 隔离。仅调用初始化、account/read 和 account/rateLimits/read，无模型回合。无需安装 Python。

- 默认目录为 ~/.codex。附加目录采用 ~/.codex-名字，名字可用字母、数字、连字符、下划线，需要有 auth.json 或 config.toml。程序也会读启动进程传入的 CODEX_HOME。Finder 启动通常不会继承终端设置。
- 去重先解析真实目录，再按 CLI 返回的邮箱、套餐和可用的工作区或账号 ID 比较。缺少邮箱时保留独立目录。同邮箱、同套餐且无工作区 ID 的多个工作区可能被合并。仅支持 ChatGPT 登录的额度。API Key 或未登录环境会跳过。一个目录中切换登录时只能看到当前登录。
- 若需要新增独立登录，可用命令 `CODEX_HOME="$HOME/.codex-work" codex login`，登录完成后刷新。自定义 shell 别名、任意路径和浏览器标签不在扫描范围内。不要复制或共享登录凭证。
- 额度按实际窗口时长排序。只返回周额度就只画一环。邮箱只在 Rust 内存中用于去重，前端只接收目录名、套餐、窗口、状态、重置卡数量和时间。应用不保存登录密钥。
- 协议参考 [Codex App Server](https://developers.openai.com/codex/app-server/)。透明窗口参考 [Tauri 配置](https://v2.tauri.app/reference/config/)，macOS 私有 API 用于本地分发。

## 开发和测试

在 `SRC/mac` 下安装好依赖后，运行 `npm run tauri -- dev` 进行本地开发。界面使用 Vue 3，原生窗口和查询逻辑使用 Tauri 2 与 Rust。

```sh
node --test src/dates.test.js
npm run build
cd src-tauri
cargo test --release --locked
```

普通测试不读取本机账号。若要联调，可在 `src-tauri` 下运行 `cargo test --release --locked read_local -- --ignored --nocapture`。输出含本机目录别名、套餐和额度信息，分享日志前请脱敏。

## 许可

本项目采用 [GNU GPL 第 3 版](LICENSE)（`GPL-3.0-only`）。额度猫是独立的社区项目，与 OpenAI 无隶属关系。
