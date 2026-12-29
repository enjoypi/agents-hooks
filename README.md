# agents-hooks

AI 编程客户端的 PreToolUse 钩子：`guard-bash` 拦截危险命令，并把 shell 命令改写为经 `clean-bash` 在干净 bash 中执行。需求见 [docs/requirements.md](docs/requirements.md)。

## 安装

只需 curl，支持 macOS（arm64）与 Linux（x86_64、aarch64）；Intel Mac 须从源码构建；不支持 Windows，可在 WSL 中使用 Linux 版：

```sh
d=$(mktemp -d)
curl -fsSL "https://github.com/enjoypi/agents-hooks/releases/latest/download/agents-hooks-$(uname -s)-$(uname -m).tar.gz" | tar -xz -C "$d"
"$d/guard-bash" install
rm -r "$d"
```

- `install [目录]`：把自身与同目录的 `clean-bash` 原子替换安装到 `<目录>`，目录默认 `~/.local/bin`；不生成配置文件；最后自检一次，失败退出 1
- 升级：重复上述命令；未自定义配置时随程序使用新版内置配置，已有配置文件则原样保留并整体覆盖内置配置，须对照新版本的 `cli/config.yaml` 自行更新或删除
- 安装后按“注册”一节注册到客户端

## 从源码构建

需要 rustup 与 stable 工具链（`rustup toolchain install stable`）：

```sh
cargo +stable build --release --locked
```

产物：`target/release/guard-bash` 与 `target/release/clean-bash`，可用 `target/release/guard-bash install` 安装。

## 发布

推送与 workspace 版本一致的 tag（如 `v1.0.0`）即由 GitHub Actions 构建 3 个平台的压缩包（含两个可执行文件）并创建 Release。

## 配置

程序内嵌默认配置 [cli/config.yaml](cli/config.yaml)，无需配置文件。要自定义时把它复制到默认路径再修改：文件整体替换内置配置，各项均必填，不允许其他字段；文件存在但读取或解析失败时拒绝全部命令。默认路径为 `$XDG_CONFIG_HOME/agents-hooks/config.yaml`；`XDG_CONFIG_HOME` 未设置或非绝对路径时用 `~/.config`。guard-bash 可用 `--config` 指定，clean-bash 始终读默认路径。

| 项 | 说明 |
|---|---|
| log_level | 日志级别：off、error、warn、info、debug、trace；日志为 OpenTelemetry 日志记录的 JSON 行（含 timeUnixNano 与 RFC 9557 进程时区时间），写 stderr，只由 guard-bash 输出 |
| cwd_file_prefix | 回传 cwd 的临时文件名前缀 |
| error_code | clean-bash 失败（命令为空、shell 无法启动）时的退出码 |
| shell.program、shell.args | 执行命令的 shell 及参数，命令作为最后一个参数；args 以 `--` 结尾，`-` 开头的命令才不被当作选项 |
| env.allow | 透传给 shell 的环境变量白名单，区分大小写；以 `*` 结尾的项按前缀匹配，如 `XDG_*` |
| env.forced | 强制注入的环境变量，白名单中的同名变量优先 |
| deny | 拒绝规则列表，每项含 pattern（正则，按 UTF-8 字符匹配）与 reason；按顺序取首个命中 |

## 注册

在各客户端的配置文件中加入 PreToolUse 钩子；文件已有其他内容时只合并 `hooks` 部分。注册后：

- 未命中 `deny` 的 shell 命令自动放行，跳过客户端的授权提示（Claude Code 的 plan 模式除外）
- 客户端按改写后的命令匹配权限规则，settings 中按原命令写的 Bash allow、ask、deny 不再可靠；要禁止的命令写进 `config.yaml` 的 `deny`
- 钩子无法启动或超时时，除设置了 `onFailure` 的 Claude Code 外，命令可能不经检查直接执行

### Claude Code

`~/.claude/settings.json`；`onFailure` 需 v2.1.295 及以上，设置后钩子失败（如 PATH 中找不到程序、超时）会拒绝全部 Bash 命令，从桌面启动客户端时建议 `command` 写绝对路径：

```json
{
  "hooks": {
    "PreToolUse": [
      {
        "matcher": "Bash",
        "hooks": [
          {
            "type": "command",
            "command": "guard-bash claude",
            "onFailure": "block",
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
            "command": "guard-bash claude",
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
            "command": "guard-bash codex",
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
            "command": "guard-bash antigravity",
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
guard-bash [--config <路径>] <claude|codex|antigravity>
guard-bash install [目录]
clean-bash <命令> [cwd 文件]
```

- guard-bash：从 stdin 读取钩子输入，向 stdout 写出决定
- clean-bash：由 guard-bash 改写后的命令调用，一般不手动执行
- 帮助：`guard-bash --help`；版本：`guard-bash --version`、`CLEAN_BASH_VERSION=1 clean-bash`（仅在不带命令时有效，不读配置，退出码见“退出码”）
- clean-bash 没有选项，`-` 开头的命令也原样执行；参数不符时退出 2
- 改写命令中的程序路径按调用时的写法原样转发：guard-bash 以含 `/` 的路径调用时取同目录的 `clean-bash`，否则按 PATH 查找；注册为 `guard-bash <协议>` 时须 `~/.local/bin` 在客户端与会话的 PATH 中；含 `/` 的相对路径在会话 `cd` 后失效，应改用程序名或绝对路径

## 退出码

| 情形 | 退出码 | 输出 |
|---|---|---|
| guard-bash 完成（含配置错误、输入非法，均输出拒绝） | 0 | 决定写 stdout |
| 命令行参数错误 | 2 | 错误写 stderr |
| guard-bash 输出写出失败 | 2（客户端按拒绝处理） | 原因写 stderr |
| clean-bash 不带命令且设置了 CLEAN_BASH_VERSION | 0 | 版本写 stdout |
| clean-bash 配置错误（含未设置 HOME） | 1 | 原因写 stderr |
| clean-bash 命令为空、shell 无法启动 | `error_code` | 原因写 stderr |
| clean-bash 成功启动 shell | 命令自身的退出码 | — |
| install 成功 | 0 | 安装位置、自定义配置路径与注册命令写 stdout |
| install 失败（目录不可写、目标被占用、同目录缺 clean-bash、未设置 HOME、自检未通过） | 1 | stderr 输出原因 |
