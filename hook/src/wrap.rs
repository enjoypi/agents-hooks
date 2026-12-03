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
            prefix: format!("command {}{option} --", quote(exe)),
        }
    }

    pub(crate) fn wrap(&self, command: &str, protocol: &dyn Protocol) -> String {
        let run = format!("{} {}", self.prefix, quote(command));
        if !protocol.keep_cwd() {
            return run;
        }
        let file = quote(&self.cwd_file);
        format!(
            "__ce() {{ {run} {file}; set -- \"$?\"; if [ -s {file} ]; then . {file}; \
             command rm -f {file}; fi; unset -f __ce; return \"$1\"; }}; __ce"
        )
    }
}

#[must_use = "pure function"]
pub fn inner_script(command: &str, cwd_file: Option<&str>) -> String {
    cwd_file.map_or_else(
        || command.to_owned(),
        |file| {
            let trap = format!(
                "[ \"$PWD\" = \"$__ce0\" ] || printf {} \"$PWD\" >|{}",
                quote("builtin cd ${ZSH_VERSION:+-q} -- %q\n"),
                quote(file)
            );
            format!("__ce0=$PWD\ntrap {} EXIT\n{command}", quote(&trap))
        },
    )
}

#[must_use = "pure function"]
pub fn quote(value: &str) -> String {
    format!("'{}'", value.replace('\'', "'\\''"))
}
