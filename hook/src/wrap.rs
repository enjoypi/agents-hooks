use crate::client::Protocol;

#[derive(Debug)]
pub struct Runner {
    cwd_file: String,
    prefix: String,
}

impl Runner {
    #[must_use = "pure function"]
    pub fn new(exe: &str, config: Option<&str>, cwd_file: String) -> Self {
        let option = config.map_or_else(String::new, |path| format!(" --config {}", quote(path)));
        Self {
            cwd_file,
            prefix: format!("command {}{option} run", quote(exe)),
        }
    }

    pub(crate) fn wrap(&self, command: &str, protocol: &dyn Protocol) -> String {
        let run = format!("{} {}", self.prefix, quote(command));
        if !protocol.keep_cwd() {
            return run;
        }
        let file = quote(&self.cwd_file);
        format!(
            "{run} {file}\n__ce_rc=$?\nif [ -s {file} ]; then IFS= read -r __ce_d <{file}; \
             if [ -n \"${{ZSH_VERSION-}}\" ]; then builtin cd -q -- \"$__ce_d\"; \
             else builtin cd -- \"$__ce_d\"; fi; command rm -f {file}; fi\n\
             __ce_ret() {{ return \"$1\"; }}; __ce_ret \"$__ce_rc\""
        )
    }
}

#[must_use = "pure function"]
pub fn inner_script(command: &str, cwd_file: Option<&str>) -> String {
    cwd_file.map_or_else(
        || command.to_owned(),
        |file| {
            let trap = format!("[ \"$PWD\" = \"$__ce0\" ] || pwd >|{}", quote(file));
            format!("__ce0=$PWD\ntrap {} EXIT\n{command}", quote(&trap))
        },
    )
}

#[must_use = "pure function"]
pub fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
