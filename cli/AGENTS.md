# cli

## 职责

- 只做参数解析、配置加载、日志初始化、读写 stdin/stdout 与退出码；钩子业务写在 `hook/`，cli 单向依赖它

## 配置

- 新增字段同步：`config.rs` 的 `File`、`config.yaml`、`tests/it/config.rs` 用例、README“配置”；测试通过 `SHIPPED_YAML` 改写出变体
- `${...}` 环境变量展开尚未实现，引入首个 secret 时在 `config::load` 实现
- `config::load` 先 canonicalize 再读：显式 `--config` 时 guard 转发绝对路径，否则不转发，run 按同一 exe 路径解析默认配置
- 不要 canonicalize exe：macOS 经符号链接调用时默认配置位置会变
- 报错文本（`guard.rs`、`shell.rs` 中的中文常量）与协议字段名不进配置：配置加载失败时也要用，是“业务字符串从配置读取”的例外

## 退出码

- guard 除参数错误外一律退出 0，错误转为该协议的拒绝输出：Claude 把 0、2 以外的退出码视为非阻塞错误，命令会绕过护栏；故禁止 panic 路径
- 参数错误固定为 2（与 clap 一致）；run 在配置不可用时固定为 1；二者是“数值常量从配置读取”的例外
- 写输出失败用 `max` 合成退出码，不引入分支，故不为写失败补分支用例
- 改动时同步 README“退出码”

## 日志

- `log.rs` 输出 OpenTelemetry 日志数据模型的 JSON 行：`timeUnixNano` 为字符串，`time` 为 RFC 9557（进程时区，jiff 读 `TZ` 或 `/etc/localtime`）；字段统一经 `record_debug` 取值，message 作 `body`，其余入 `attributes`
- 时间只在真正写日志时取，默认 warn 级别下正常路径不触发时区加载

## run

- 不初始化日志：exec 后它的 stderr 即命令的 stderr
- exec 成功后进程被替换、不写 profraw；exec 失败路径只在子进程里测：std 的 exec 会临时替换进程 `environ`，in-process 调用会让并行测试的 spawn 偶发 EFAULT（Bad address）

## install

- 默认配置由 `include_str!` 内嵌 `config.yaml`，发布的二进制自带；已有配置一律保留
- 先复制为 `*.tmp` 再 rename：原地覆盖正在使用的二进制，macOS 签名缓存会让新进程被杀（137），客户端视为非阻塞错误，命令绕过护栏
- 自检直接在进程内调用 guard，不 spawn 安装后的二进制
- 测试只能经子进程调用 `CARGO_BIN_EXE`：in-process 时 `current_exe` 是测试程序本身
- 发布二进制只由 GitHub Actions 构建：本机产物嵌有 `~/.cargo/registry` 绝对路径（含用户名），`strip` 去不掉

## 测试

- 临时文件写 `CARGO_TARGET_TMPDIR`
- 子进程须正常退出：被 kill 的进程不写 profraw，覆盖率漏计
- 若在进程内用 scoped subscriber 捕获日志，须先注册一个常驻占位 `Dispatch`：只有 1 个 dispatcher 时 tracing-core 按当前线程计算 callsite interest，并行测试中无 subscriber 的线程会把 interest 缓存成 never，日志丢失
- 含被拒命令的测试文件用 Write 写入，shell heredoc 会被钩子拦截
