# cli

## 职责

- 只做参数解析、配置加载、日志初始化、读写 stdin/stdout 与退出码；钩子业务写在 `hook/`，cli 单向依赖它

## 配置

- 新增字段同步：`config.rs` 的 `File`、`config.yaml`、`tests/it/config.rs` 用例、README“配置”；测试通过 `SHIPPED_YAML` 改写出变体
- 自定义配置（默认路径的文件）改动立即作用于下一次命令；改完跑一次 `true` 与 `npx x` 验证，被拒或失效用 Edit/Write 恢复（二者不经钩子）
- `deny` 三条正则首部相同，须同改：各改各的会漏拦 `bash -c "…"` 与 `/usr/bin/…` 写法；slimind 仓库的 `cli/config.yaml` 有同源规则（另禁 grep、find），正则改动须同步过去；前缀词不加 `xargs`（slimind 须放行 `ls | xargs grep`），`command` 后的选项排除含 `v`、`V` 的（放行 `command -v npm`），路径部分排除 `=`（放行 `PYTHON=/usr/bin/python3 make`）
- 默认配置由 `config.rs` 用 `include_str!` 内嵌，仅在默认路径的文件不存在时使用；其他读取错误、`--config` 指定的文件不存在一律报错，避免静默丢掉用户的规则
- 配置报错只取 `without_snippet()`：默认带出错行附近原文，会把密钥送进模型上下文
- `env.allow` 不放 secrets：同用户进程可用 `ps -E` 读进程环境
- `env.allow` 的前缀匹配规则在 `config.rs` 的 `Env::allows` 与 `scripts/e2e/settings.ts` 的 `allowedVars` 各有一份，须同改
- `${...}` 环境变量展开尚未实现，引入首个 secret 时在 `config::load` 实现
- 两个 bin 共用 lib：`guard-bash`（钩子与 install）、`clean-bash`（干净执行）；配置目录名仍为 `agents-hooks`
- 路径一律原样转发：改写命令的程序路径取 guard-bash 的 argv[0] 同目录的 `clean-bash`（不含 `/` 时只写名字）；clean-bash 不收 `--config`，始终按 XDG 解析；不 canonicalize，否则经 PATH 注册时改写命令会变成绝对路径
- 默认路径只在 `xdg.rs` 解析，只读 `HOME`、`XDG_CONFIG_HOME` 环境变量，不用 `env::home_dir`（getpwuid 兜底使失败分支无法测试）；XDG 目录名在加载配置前就要用，是“默认值从配置读取”的例外
- argv[0] 须在 `try_parse_from` 前取：空 args 时 clap 先报错，取空串的分支才可测
- 报错文本（`guard.rs`、`shell.rs` 中的中文常量）与协议字段名不进配置：配置加载失败时也要用，是“业务字符串从配置读取”的例外

## 退出码

- guard 除参数错误、写输出失败外一律退出 0，错误转为该协议的拒绝输出；写输出失败退出 2 并向 stderr 写原因（Codex 要求退出 2 带原因）：Claude 把 0、2 以外的退出码视为非阻塞错误，命令会绕过护栏；故禁止 panic 路径
- guard 先读完 stdin 再加载配置：配置出错时提前退出会让写 stdin 的一方收到 EPIPE（CI 上偶发测试失败）
- 参数错误固定为 2（与 clap 一致）；clean-bash 在配置不可用时固定为 1；三者（含写输出失败的 2）是“数值常量从配置读取”的例外
- 其余命令写输出失败用 `max` 合成退出码，不引入分支，故不为写失败补分支用例
- 改动时同步 README“退出码”

## 日志

- `log.rs` 输出 OpenTelemetry 日志数据模型的 JSON 行：`timeUnixNano` 为字符串，`time` 为 RFC 9557（进程时区，jiff 读 `TZ` 或 `/etc/localtime`）；字段统一经 `record_debug` 取值，message 作 `body`，其余入 `attributes`
- 须关闭 `log_internal_errors`：stderr 不可写时它会 `eprintln!` 而 panic，来不及输出拒绝；该方法只在 `event_format` 之前可用
- 时间只在真正写日志时取，默认 warn 级别下正常路径不触发时区加载

## clean-bash

- 不初始化日志：exec 后它的 stderr 即命令的 stderr
- 版本号由环境变量 `CLEAN_BASH_VERSION` 触发，仅在不带命令时生效（否则用户 export 后所有命令都不执行却显示成功），先于配置加载：配置损坏时也要能查版本，变量名是“默认值从配置读取”的例外；它不在 `env.allow` 中，不会传给命令
- clean-bash 不用 clap、没有任何选项，改写命令无需 `--`；`shell.args` 以 `--` 结尾，否则 `-` 开头的命令被 bash 当作选项
- clean-bash 的测试（含经外层 shell 间接调用）须设 `XDG_CONFIG_HOME` 指向 `support::xdg` 写好的目录：本机的自定义配置会掩盖问题，CI 上没有；`support::xdg` 先写临时文件再 rename，并行用例同时写不会读到半截；本地用 `XDG_CONFIG_HOME=/tmp/empty-xdg bun scripts/check.ts` 模拟
- stdin 置空：Claude Code 见命令含 `<` 即不加 `< /dev/null`，继承的 socket 永不 EOF，不带路径的 `rg` 等永久挂起；改写命令已不含 `<`，置空仍防命令自身含 `<` 的情形；接入新客户端时先确认其 shell 工具不向命令写 stdin，否则数据会被静默丢弃
- exec 成功后进程被替换、不写 profraw；exec 失败路径只在子进程里测：std 的 exec 会临时替换进程 `environ`，in-process 调用会让并行测试的 spawn 偶发 EFAULT（Bad address）

## install

- 不写配置文件；已有配置一律保留
- 先复制为 `*.tmp` 再 rename：原地覆盖正在使用的二进制，macOS 签名缓存会让新进程被杀（137），客户端视为非阻塞错误，命令绕过护栏
- 自检在进程内调用 guard，不 spawn 安装后的 guard-bash；另运行一次安装后的 `clean-bash true`，确认 shell 可用
- 先装 clean-bash 再装 guard-bash：guard-bash 一旦更新即改写为新格式，clean-bash 须已就位
- 测试只能经子进程调用 `CARGO_BIN_EXE`：in-process 时 `current_exe` 是测试程序本身；须设 `XDG_CONFIG_HOME` 或 `HOME` 到临时目录，否则读到开发者真实配置
- 发布二进制只由 GitHub Actions 构建：本机产物嵌有 `~/.cargo/registry` 绝对路径（含用户名），`strip` 去不掉

## 测试

- 不带 `--config` 的用例只在子进程里跑并设 `HOME`、`XDG_CONFIG_HOME`：in-process 会读开发者真实 `~/.config`，且改进程环境需 unsafe；不用 `env_clear`，否则丢 `LLVM_PROFILE_FILE`、覆盖率漏计
- 临时文件写 `CARGO_TARGET_TMPDIR`
- 要执行的文件由子进程（`cp`）写入，不在测试进程内写：并行用例 fork 的子进程会短暂继承写句柄，Linux 上执行时偶发 `Text file busy`
- 子进程须正常退出：被 kill 的进程不写 profraw，覆盖率漏计
- 若在进程内用 scoped subscriber 捕获日志，须先注册一个常驻占位 `Dispatch`：只有 1 个 dispatcher 时 tracing-core 按当前线程计算 callsite interest，并行测试中无 subscriber 的线程会把 interest 缓存成 never，日志丢失
- 含被拒命令的测试文件用 Write 写入，shell heredoc 会被钩子拦截
