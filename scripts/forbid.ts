import { $ } from "bun";

const code = /\.rs$|^scripts\/[^/]+\.ts$/;
const manifest = /(^|\/)Cargo\.toml$|^rust-toolchain\.toml$|^\.cargo\/config\.toml$/;
const self = "scripts/forbid.ts";
const maxLines = 512;
const banned = [
  /#!?\[[^\]]*\bfeature\s*\(/,
  /coverage\(off\)/,
  /coverage_nightly/,
  /cargo-features/,
  /^\s*\[\s*unstable\s*[\].]/,
  /(^|[\s"'`=])-Z(?=[a-z"'\s]|$)/,
];
const comment = /^\s*(\/\/|\/\*)/;
const read = (path: string) => Bun.file(path).text().catch((e) => (e.code === "ENOENT" ? "" : Promise.reject(e)));
const listed = await $`git ls-files -z --cached --others --exclude-standard`.text();
const paths = listed.split("\0").filter((f) => code.test(f) || manifest.test(f));
if (!paths.length) throw new Error("forbid 扫描清单为空");
const texts = await Promise.all(paths.map(read));
const hits = paths.flatMap((path, k) => {
  const lines = (texts[k] ?? "").split("\n");
  const rules = [...(path === self ? [] : banned), ...(code.test(path) ? [comment] : [])];
  const found = lines.flatMap((line, i) => {
    const rule = rules.find((re) => re.test(line));
    return rule ? [`${path}:${i + 1} 含禁用项 ${rule === comment ? "注释" : rule}`] : [];
  });
  const long = code.test(path) && lines.length - 1 > maxLines ? [`${path} ${lines.length - 1} 行，超过 ${maxLines}`] : [];
  return [...found, ...long];
});
if (hits.length) {
  console.error(hits.join("\n"));
  process.exit(1);
}
