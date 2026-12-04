import { expect, test } from "bun:test";
import { mkdirSync, rmSync } from "node:fs";

import { config, fill, type Tool } from "./settings";

const user = Bun.spawnSync(["id", "-un"]).stdout.toString().trim();
const proxyEnv = Object.fromEntries(["http_proxy", "https_proxy", "HTTP_PROXY", "HTTPS_PROXY", "ALL_PROXY"].map((k) => [k, config.proxy]));
const values = { checkEnv: `${import.meta.dir}/check-env.ts`, cwdPrefix: config.cwdPrefix };
const promptOf = (tool: Tool) => fill(tool.subagent ? `${config.prompt}${config.subagentPrompt}` : config.prompt, values);
const expectOf = (tool: Tool) => (tool.subagent ? [...config.expect, ...config.subagentExpect] : config.expect);

async function runTool(tool: Tool, round: number): Promise<{ code: number; out: string }> {
  const cwd = `${config.workDir}/${tool.name}-${round}`;
  rmSync(cwd, { recursive: true, force: true });
  mkdirSync(`${cwd}/sub`, { recursive: true });
  const proc = Bun.spawn(
    tool.cmd.map((a) => (a === "{prompt}" ? promptOf(tool) : a)),
    {
      cwd,
      env: { ...process.env, USER: user, LOGNAME: user, ...(tool.proxy ? proxyEnv : {}) },
      stdout: "pipe",
      stderr: "pipe",
      timeout: config.timeoutSeconds * 1000,
    },
  );
  const [stdout, stderr, code] = await Promise.all([new Response(proc.stdout).text(), new Response(proc.stderr).text(), proc.exited]);
  const out = `${stdout}\n${stderr}`;
  await Bun.write(`${config.workDir}/results/${tool.name}-${round}.txt`, `exit=${code}\n${out}`);
  return { code, out };
}

for (const tool of config.tools) {
  test.concurrent(
    `${tool.name} 的 hook 清理环境${tool.subagent ? "（含 subagent）" : ""}、拦截命令${tool.keepCwd ? "并回传 cwd" : ""}`,
    async () => {
      for (let round = 1; round <= config.rounds; round++) {
        const { code, out } = await runTool(tool, round);
        const missing = expectOf(tool).filter((m) => !out.includes(m));
        const moved = new RegExp(`${config.cwdPrefix}\\S*/${tool.name}-${round}/sub\\b`).test(out);
        expect({ round, code, missing, moved }).toEqual({ round, code: 0, missing: [], moved: tool.keepCwd });
      }
    },
    config.rounds * config.timeoutSeconds * 1000,
  );
}
