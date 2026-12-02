# cli

## 职责

- 只做参数解析、配置加载、日志初始化与退出码；业务不写进 cli，出现首个业务功能时另建 crate，由 cli 单向依赖它

## 配置

- 新增字段同步：`config.rs` 的 `File`、`config.yaml`、`tests/it/support.rs` 的 `YAML` 与 `tests/it/config.rs` 用例、README“配置”；`config.yaml` 漏改会被 `shipped_config_logs_ready` 拦住
- `${...}` 环境变量展开尚未实现，引入首个 secret 时在 `config::load` 实现

## 退出码

- 参数与配置错误固定为 2：此时配置尚不可用，且与 clap 一致；是“数值常量从配置读取”的例外
- 写输出失败用 `max` 合成退出码，不引入分支，故不为写失败补用例
- 改动时同步 README“退出码”

## 测试

- 临时文件写 `CARGO_TARGET_TMPDIR`
- 子进程须正常退出：被 kill 的进程不写 profraw，覆盖率漏计
- 若在进程内用 scoped subscriber 捕获日志，须先注册一个常驻占位 `Dispatch`：只有 1 个 dispatcher 时 tracing-core 按当前线程计算 callsite interest，并行测试中无 subscriber 的线程会把 interest 缓存成 never，日志丢失
