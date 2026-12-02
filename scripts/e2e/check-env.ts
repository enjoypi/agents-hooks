import { allowedVars, config, fill } from "./settings";

const { nestedPrefix, pass, fail } = config.checkEnv;
const label = process.argv[2] ?? "";
const allowed = await allowedVars();
const leaks = Object.keys(process.env)
  .filter((name) => !allowed.has(name))
  .sort();
console.log(leaks.length === 0 ? fill(pass, { label }) : fill(fail, { label, items: leaks.join(",") }));
const own = leaks.length === 0 ? 0 : 1;
const nested = label.startsWith(nestedPrefix)
  ? own
  : (Bun.spawnSync([process.execPath, import.meta.path, `${nestedPrefix}${label}`], { stdout: "inherit", stderr: "inherit" }).exitCode ?? 1);
process.exit(Math.max(own, nested));
