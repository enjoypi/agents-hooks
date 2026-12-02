use crate::support::{Outcome, bash, json, shipped_guard};

static ALLOWED: [&str; 19] = [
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
];

static DENIED: [&[&str]; 6] = [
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
    ],
    &[
        "python x.py",
        "python3 -c 1",
        "/usr/bin/python3 x",
        "echo a\npython x.py",
        "bash -c \"python3 x\"",
        "sh -ec 'python x'",
    ],
    &["pip install a", "pip3 install a", "eval \"pip install a\""],
    &[
        "npm i",
        "pnpm i",
        "npx tsc",
        "yarn add a",
        "cd a && /usr/bin/npm x",
        "echo a\nnpm i",
        "zsh -xc 'npm i'",
    ],
    &["perl -e 1", "ruby x.rb"],
    &[
        "git push --force origin main",
        "git push -f",
        "git push origin main -f",
        "git push -fu origin main",
        "git -C /tmp/repo push --force",
        "git push --force-with-lease --force origin main",
        "git commit -m x; git push --force",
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
