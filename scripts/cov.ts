import { $ } from "bun";
import { unlink } from "node:fs/promises";
import { homedir } from "node:os";
import { dirname, join } from "node:path";

const out = "target/llvm-cov.json";
const env = { ...process.env, CARGO_INCREMENTAL: "0", RUSTC_WORKSPACE_WRAPPER: "clippy-driver" };
const args = ["--workspace", "--branch", "--no-cfg-coverage", "--no-cfg-coverage-nightly"];
const stamp = Bun.file("target/llvm-cov-stamp.txt");
const optional = (path: string) => Bun.file(path).text().catch(() => "");
const configs = [".cargo/config", ".cargo/config.toml", "clippy.toml", ".clippy.toml", "rust-toolchain", "rust-toolchain.toml"];
const watched = /RUSTFLAGS$|^(RUSTC_WRAPPER|CLIPPY_CONF_DIR|CARGO_PROFILE_.+)$/;
const ancestors = (dir: string): string[] => (dir === dirname(dir) ? [dir] : [dir, ...ancestors(dirname(dir))]);

async function sync() {
  const metadata = await $`cargo metadata --no-deps --format-version 1`.text();
  const packages = JSON.parse(metadata).packages;
  const members = packages.map((pkg: { manifest_path: string }) => dirname(pkg.manifest_path));
  const cargoHome = process.env.CARGO_HOME ?? `${homedir()}/.cargo`;
  const dirs = new Set([...ancestors(process.cwd()), ...members, process.env.CLIPPY_CONF_DIR ?? "."]);
  const files = [
    ...[...dirs].flatMap((dir) => configs.map((name) => join(dir, name))),
    join(cargoHome, "config"),
    join(cargoHome, "config.toml"),
  ];
  const vars = Object.entries(process.env)
    .filter(([name]) => watched.test(name))
    .map(([name, value]) => `${name}=${value}`)
    .sort();
  const targets = packages
    .flatMap((pkg: { name: string; targets: { name: string }[] }) => [pkg.name, ...pkg.targets.map((x) => x.name)])
    .sort();
  const hard = await Promise.all([$`rustc -vV`.text(), $`cargo llvm-cov --version`.text(), targets.join("\n")]);
  const soft = await Promise.all([
    Bun.file("Cargo.toml").text(),
    Bun.file("Cargo.lock").text(),
    ...files.map(optional),
    metadata,
    vars.join("\n"),
  ]);
  const key = [hard, soft].map((inputs) => Bun.hash(inputs.join("\0")).toString());
  const [oldHard, oldSoft] = (await stamp.text().catch(() => "")).split("\n");
  if (oldHard !== key[0]) await $`cargo llvm-cov clean`;
  else if (oldSoft !== key[1]) await $`cargo llvm-cov clean --workspace`;
  else {
    const profraw = Array.from(new Bun.Glob("target/llvm-cov-target/*.profraw").scanSync());
    await Promise.all(profraw.map((f) => unlink(f)));
  }
  await Bun.write(stamp, key.join("\n"));
}

await sync();
const done = await $`cargo llvm-cov test ${args} --json --output-path ${out} --no-clean`.env(env).nothrow();
if (done.exitCode !== 0) process.exit(done.exitCode);
const { files, totals } = (await Bun.file(out).json()).data[0];
const gap = (kind: string) => totals[kind].covered !== totals[kind].count;
console.log(`branches ${totals.branches.covered}/${totals.branches.count} regions ${totals.regions.covered}/${totals.regions.count}`);
if (totals.regions.count === 0) {
  console.error("regions 计数为 0，插桩未生效");
  process.exit(1);
}
if (gap("branches")) {
  console.error("branches 覆盖率未达 100%，先补齐 branch，再看 region");
  for (const { branches, filename } of files) {
    for (const [line, column, , , hit, miss] of branches) {
      if (!hit || !miss) console.error(`${filename}:${line}:${column} 真 ${hit} 假 ${miss}`);
    }
  }
  process.exit(1);
}
if (gap("regions")) {
  console.error("regions 覆盖率未达 100%");
  await $`cargo llvm-cov report --branch --show-missing-lines 1>&2`.nothrow();
  console.error("怀疑旧产物混入时先跑 cargo llvm-cov clean");
  process.exit(1);
}
