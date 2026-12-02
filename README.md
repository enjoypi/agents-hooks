# agents-hooks

AI 编程客户端的 PreToolUse 钩子：拦截危险命令，并把 shell 命令改写为在干净 bash 中执行。需求见 [docs/requirements.md](docs/requirements.md)。

## 安装

只需 curl，支持 macOS（arm64、x86_64）与 Linux（x86_64、aarch64）：

```sh
curl -fsSL -o /tmp/agents-hooks "https://github.com/enjoypi/agents-hooks/releases/latest/download/agents-hooks-$(uname -s)-$(uname -m)"
chmod +x /tmp/agents-hooks
/tmp/agents-hooks install
rm /tmp/agents-hooks
```

- `install [目录]`：把自身原子替换安装为 `<目录>/agents-hooks`，目录默认 `~/.local/bin`；默认配置路径（见“配置”）没有文件时写入内置默认配置，已有则保留；最后自检一次，失败退出 1
- 升级：重复上述命令，配置不受影响；0.3 及更早版本的配置在 bin 同目录的 `agents-hooks.yaml`，须手动移到默认配置路径
- 安装后按“注册”一节注册到客户端

## 从源码构建

需要 rustup 与 stable 工具链（`rustup toolchain install stable`）：

```sh
cargo +stable build --release --locked
```

产物：`target/release/agents-hooks`，可用 `target/release/agents-hooks install` 安装。

## 发布

推送与 workspace 版本一致的 tag（如 `v0.3.0`）即由 GitHub Actions 构建 4 个平台的二进制并创建 Release。

## 配置

YAML 文件，各项均必填，不允许其他字段。示例见 `cli/config.yaml`。未传 `--config` 时读取 `$XDG_CONFIG_HOME/agents-hooks/config.yaml`；`XDG_CONFIG_HOME` 未设置或非绝对路径时用 `~/.config`。guard 改写的命令只在显式传入时原样转发 `--config`。

| 项 | 说明 |
|---|---|
| log_level | 日志级别：off、error、warn、info、debug、trace；日志为 OpenTelemetry 日志记录的 JSON 行（含 timeUnixNano 与 RFC 9557 进程时区时间），写 stderr，只由 guard 输出 |
| cwd_file_prefix | 回传 cwd 的临时文件名前缀 |
| run_error_code | run 失败（命令为空、shell 无法启动）时的退出码 |
| shell.program、shell.args | 执行命令的 shell 及参数，命令作为最后一个参数 |
| env.allow | 透传给 shell 的环境变量白名单 |
| env.forced | 强制注入的环境变量，白名单中的同名变量优先 |
| deny | 拒绝规则列表，每项含 pattern（正则，按 UTF-8 字符匹配）与 reason；按顺序取首个命中 |

## 注册

在各客户端的配置文件中加入 PreToolUse 钩子；文件已有其他内容时只合并 `hooks` 部分。

### Claude Code

`~/.claude/settings.json`：

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "agents-hooks guard claude",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

### Qoder CLI CN

`~/.qoder-cn/settings.json`，格式同 Claude Code，协议也用 `claude`：

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "agents-hooks guard claude",
            "name": "guard",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

### Codex CLI

`~/.codex/config.toml` 开启钩子：

```toml
[features]
hooks = true
```

`~/.codex/hooks.json`：

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "agents-hooks guard codex",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

新增或改动 `hooks.json` 后须在 TUI 中信任一次，否则钩子不运行。

### Antigravity

`~/.gemini/config/hooks.json`（普通文件，不用软链接），顶层键为钩子名：

```json
{
  "guard": {
    "PreToolUse": [
      {
        "matcher": "run_command",
        "hooks": [
          {
            "type": "command",
            "command": "agents-hooks guard antigravity",
            "timeout": 10
          }
        ]
      }
    ]
  }
}
```

## 运行

```sh
agents-hooks [--config <路径>] guard <claude|codex|antigravity>
agents-hooks [--config <路径>] run <命令> [cwd 文件]
agents-hooks install [目录]
```

- guard：从 stdin 读取钩子输入，向 stdout 写出决定
- run：由 guard 改写后的命令调用，一般不手动执行
- 帮助：`agents-hooks --help`；版本：`agents-hooks --version`
- 改写命令中的程序路径与 `--config` 均按调用时的写法原样转发：注册为 `agents-hooks guard <协议>` 时须 `~/.local/bin` 在客户端与会话的 PATH 中；含 `/` 的相对路径在会话 `cd` 后失效，应改用程序名或绝对路径

## 退出码

| 情形 | 退出码 | 输出 |
|---|---|---|
| guard 完成（含配置错误、输入非法，均输出拒绝） | 0 | 决定写 stdout |
| 命令行参数错误 | 2 | 错误写 stderr |
| guard 输出写出失败 | 1 | — |
| run 配置错误（含未设置 HOME） | 1 | 原因写 stderr |
| run 命令为空、shell 无法启动 | `run_error_code` | 原因写 stderr |
| run 成功启动 shell | 命令自身的退出码 | — |
| install 成功 | 0 | 安装位置、配置路径与注册命令写 stdout |
| install 失败（目录不可写、目标被占用、未设置 HOME、自检未通过） | 1 | stderr 输出原因 |
