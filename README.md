# harness-rs

命令行程序：读取配置、初始化日志后退出。需求见 [docs/requirements.md](docs/requirements.md)。

## 前置条件

- macOS 或 Linux
- rustup 与 stable 工具链：`rustup toolchain install stable`

## 构建

```sh
cargo +stable build --release --locked
```

产物：`target/release/cli`。

## 配置

YAML 文件，各项均必填，不允许其他字段。示例见 `cli/config.yaml`。

| 项 | 说明 |
|---|---|
| log_level | 日志级别：off、error、warn、info、debug、trace；日志为 JSON 行，写 stderr |

## 运行

```sh
./target/release/cli --config cli/config.yaml
```

- 帮助：`./target/release/cli --help`
- 成功时写一条 `ready` 日志后退出（log_level 为 info 或更详细时可见）

## 退出码

| 情形 | 退出码 | 输出 |
|---|---|---|
| 运行成功、`--help` | 0 | 帮助写 stdout，日志写 stderr |
| 命令行参数错误 | 2 | 错误写 stderr |
| 配置错误（文件不存在、YAML 无效、缺少或未知字段、取值无效） | 2 | stderr 输出 `路径: 原因` |
| `--help` 输出写出失败 | 1 | — |

错误信息写出失败时退出码仍为 2。
