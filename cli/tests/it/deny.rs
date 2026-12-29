use crate::support::{Outcome, bash, json, shipped_guard};

static ALLOWED: [&str; 44] = [
    "rm -rf ~/tmp/x",
    "rm -rf /tmp/x",
    "rm x",
    "echo 'rm -rf /'",
    "cat .env",
    "tree",
    "node x.ts",
    "bun x tsc",
    "ls node_modules",
    "uv run python x.py",
    "git commit -m \"python3 support\"",
    "grep -abc \"python x\" f",
    "echo 'npm is banned'",
    "git push origin main",
    "git push -n origin main",
    "git push --no-verify",
    "git push --force-with-lease origin main",
    "git push --force-with-lease --force-if-includes origin main",
    "git commit -m \"docs: 说明 git push --force\"",
    "/usr/bin/git push origin main",
    "/usr/bin/git push --force-with-lease",
    "bash -c \"git push --force-with-lease\"",
    "git push --force-with-lease;ls",
    "git push origin main;ls -f",
    ".git/hooks/pre-push -f",
    "ls /usr/bin/git /bin/rm",
    "rg 'git push --force'",
    "/bin/rm -rf /tmp/a",
    "bash -c \"/bin/rm -rf /tmp/a\"",
    "rm -rf /tmp/a;ls",
    "rg '(npm|pnpm)'",
    "rg '(perl|ruby)' src",
    "git commit -m \"docs(npm): x\"",
    "python-config --help",
    "find . -name a",
    "command -v npm",
    "if ! command -v npx >/dev/null; then ls; fi",
    "git push origin rel-$(date +%s)",
    "git push origin main\nls -f",
    "rm -rf \"$HOME\"/tmp",
    "rm -rf ${HOME}/tmp",
    "rm -r build # clean /",
    "UV_PYTHON=/opt/homebrew/bin/python3.12 uv sync",
    "env PYTHON=/usr/bin/python3 make",
];

static DENIED: [&[&str]; 3] = [
    &[
        "rm -rf /",
        "rm -fr / ",
        "rm -rf /*",
        "rm -rf ~",
        "rm -rf ~/",
        "rm -rf ~/*",
        "rm -rf $HOME",
        "rm -rf $HOME/*",
        "rm -rf \"$HOME\"/*",
        "rm -rf \"$HOME\"",
        "ls; rm -fr /",
        "bash -c 'rm -rf ~'",
        "/bin/rm -rf /",
        "bash -c \"/bin/rm -rf ~\"",
        "rm -rf /\necho done",
        "rm -rf $HOME>out",
        "(rm -rf ~)",
        "echo `rm -rf /`",
        "rm -rf --no-preserve-root /",
        "rm -Rf /",
        "rm -r -f /",
        "rm --recursive --force /",
        "rm -rfv ~",
        "rm -rf -- /",
        "rm -rf \"/\"",
        "rm -rf \"$HOME/\"",
        "rm -rf ${HOME}",
        "rm -rf \"${HOME}\"",
        "rm -rf build ~",
        "rm -rf build \\\n ~",
        "sudo rm -rf /",
    ],
    &[
        "python x.py",
        "python3 -c 1",
        "/usr/bin/python3 x",
        "echo a\npython x.py",
        "bash -c \"python3 x\"",
        "sh -ec 'python x'",
        "python3<<EOF\nprint(1)\nEOF",
        "python\n",
        "python;ls",
        "pip install a",
        "pip3 install a",
        "eval \"pip install a\"",
        "pip3&&ls",
        "npm i",
        "pnpm i",
        "npx tsc",
        "yarn add a",
        "cd a && /usr/bin/npm x",
        "echo a\nnpm i",
        "zsh -xc 'npm i'",
        "npm;ls",
        "yarn\nls",
        "perl -e 1",
        "perl<a.pl",
        "ruby x.rb",
        "ruby>out",
        "PYTHONPATH=. python x.py",
        "FOO=\"a b\" npm i",
        "sudo -E pip install x",
        "exec python x.py",
        "command npm i",
        "if true; then npm i; fi",
        "for f in a b; do python $f; done",
        "time npm i",
        "{ npm i; }",
        "python3.12 x.py",
        "bash -l -c 'npm i'",
        "bash -euo pipefail -c 'npm i'",
    ],
    &[
        "git push --force origin main",
        "git push -f",
        "git push origin main -f",
        "git push -fu origin main",
        "git -C /tmp/repo push --force",
        "git push --force-with-lease --force origin main",
        "git commit -m x; git push --force",
        "bash -c \"git push --force\"",
        "sh -c 'git push -f'",
        "eval \"git push -f\"",
        "/usr/bin/git push -f",
        "/usr/bin/git -C /r push -f",
        "git push --force;ls",
        "git push --force&&ls",
        "git push -f|cat",
        "git push origin main -f>out",
        "(git push --force)",
        "echo `git push -f`",
        "sudo git push -f",
        "git push origin +main",
        "git push origin '+main'",
        "git push --mirror",
        "git push origin main \\\n --force",
        "git push origin main \\\n--force",
        "git push \"--force\"",
        "git -C \"/a b\" push --force",
    ],
];

fn decision(command: &str) -> Outcome<(String, String)> {
    let out = shipped_guard("claude", &bash(command))?.1;
    let value = json(&out)?;
    let field = value
        .pointer("/hookSpecificOutput/permissionDecision")
        .and_then(|item| item.as_str())
        .unwrap_or_default()
        .to_owned();
    Ok((field, out))
}

#[test]
fn shipped_rules_allow_others() {
    for command in ALLOWED {
        assert_eq!(decision(command).unwrap().0, "allow", "{command}");
    }
}

#[test]
fn shipped_rules_deny_each_group() {
    let mut seen: Vec<String> = Vec::new();
    for group in DENIED {
        let expected = decision(group.first().unwrap()).unwrap().1;
        for command in group {
            let (field, out) = decision(command).unwrap();
            assert_eq!((field.as_str(), &out), ("deny", &expected), "{command}");
        }
        assert!(!seen.contains(&expected), "distinct reason {expected}");
        seen.push(expected);
    }
}
