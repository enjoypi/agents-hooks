import { $ } from "bun";

const env = { ...process.env, CARGO_TERM_COLOR: process.stdout.isTTY ? "always" : "never" };
const noise = /process didn't exit successfully: `clippy-driver/;
const clean = (text: string) =>
  text
    .split("\n")
    .filter((line) => !noise.test(line))
    .join("\n");
const steps = [
  { name: "lints", summary: true, run: $`bun scripts/lints.ts --check` },
  { name: "forbid", summary: false, run: $`bun scripts/forbid.ts` },
  { name: "fmt", summary: false, run: $`cargo fmt --all --check` },
  { name: "cov", summary: true, run: $`bun scripts/cov.ts` },
  { name: "tsc", summary: false, run: $`bun install --frozen-lockfile && bun x tsc`.cwd("scripts") },
];
const codes = await Promise.all(
  steps.map(async ({ name, summary, run }) => {
    const start = performance.now();
    const { exitCode, stdout, stderr } = await run.env(env).nothrow().quiet();
    const took = `${((performance.now() - start) / 1000).toFixed(1)}s`;
    if (exitCode === 0) {
      const last = summary ? stdout.toString().trimEnd().split("\n").pop() : "";
      console.log(last ? `ok ${name} ${took}：${last}` : `ok ${name} ${took}`);
    } else {
      console.error(`fail ${name} ${took}\n${clean(stdout.toString())}${clean(stderr.toString())}`);
    }
    return exitCode;
  }),
);
process.exit(codes.find((exitCode) => exitCode !== 0) ?? 0);
