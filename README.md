# agents-hooks

AI 编程客户端的 PreToolUse 钩子：拦截危险命令，并把 shell 命令改写为在干净 bash 中执行。需求见 [docs/requirements.md](docs/requirements.md)。

## 前置条件

- macOS 或 Linux，PATH 中有 bash
- rustup 与 stable 工具链：`rustup toolchain install stable`

## 构建

```sh
cargo +stable build --release --locked
```

产物：`target/release/agents-hooks`。

## 配置

YAML 文件，各项均必填，不允许其他字段。示例见 `cli/config.yaml`。未传 `--config` 时读取与可执行文件同名的 `.yaml`（如 `agents-hooks.yaml`）。

| 项 | 说明 |
|---|---|
| log_level | 日志级别：off、error、warn、info、debug、trace；日志为 OpenTelemetry 日志记录的 JSON 行（含 timeUnixNano 与 RFC 9557 进程时区时间），写 stderr，只由 guard 输出 |
| cwd_file_prefix | 回传 cwd 的临时文件名前缀 |
| run_error_code | run 失败（命令为空、shell 无法启动）时的退出码 |
| shell.program、shell.args | 执行命令的 shell 及参数，命令作为最后一个参数 |
| env.allow | 透传给 shell 的环境变量白名单 |
| env.forced | 强制注入的环境变量，白名单中的同名变量优先 |
| deny | 拒绝规则列表，每项含 pattern（正则，按 UTF-8 字符匹配）与 reason；按顺序取首个命中 |

## 运行

```sh
agents-hooks [--config <路径>] guard <claude|codex|antigravity>
agents-hooks [--config <路径>] run <命令> [cwd 文件]
```

- guard：从 stdin 读取钩子输入，向 stdout 写出决定
- run：由 guard 改写后的命令调用，一般不手动执行
- 帮助：`agents-hooks --help`

注册方式：

| 客户端 | 协议 | 注册位置 |
|---|---|---|
| Claude Code | `claude` | `~/.claude/settings.json` |
| Qoder CLI CN | `claude` | `~/.qoder-cn/settings.json` |
| Codex CLI | `codex` | `~/.codex/hooks.json`，改动后须在 TUI 中信任一次 |
| Antigravity | `antigravity` | `~/.gemini/config/hooks.json` |

## 退出码

| 情形 | 退出码 | 输出 |
|---|---|---|
| guard 完成（含配置错误、输入非法，均输出拒绝） | 0 | 决定写 stdout |
| 命令行参数错误 | 2 | 错误写 stderr |
| guard 输出写出失败 | 1 | — |
| run 配置错误 | 1 | stderr 输出 `路径: 原因` |
| run 命令为空、shell 无法启动 | `run_error_code` | 原因写 stderr |
| run 成功启动 shell | 命令自身的退出码 | — |
