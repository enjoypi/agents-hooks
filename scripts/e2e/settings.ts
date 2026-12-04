export type Tool = { name: string; cmd: string[]; proxy: boolean; keepCwd: boolean; subagent: boolean };

export type CheckEnv = { shellVars: string[]; nestedPrefix: string; pass: string; fail: string };

export type E2EConfig = {
  proxy: string;
  rounds: number;
  timeoutSeconds: number;
  workDir: string;
  hookConfig: string;
  cwdPrefix: string;
  checkEnv: CheckEnv;
  prompt: string;
  subagentPrompt: string;
  subagentExpect: string[];
  expect: string[];
  tools: Tool[];
};

type HookConfig = { env: { allow: string[]; forced: Record<string, string> } };

const parse = async <T>(path: string) => Bun.YAML.parse(await Bun.file(path).text()) as T;

export const config = await parse<E2EConfig>(`${import.meta.dir}/config.yaml`);

export async function allowedVars(): Promise<Set<string>> {
  const hook = await parse<HookConfig>(`${import.meta.dir}/${config.hookConfig}`);
  return new Set([...hook.env.allow, ...Object.keys(hook.env.forced), ...config.checkEnv.shellVars]);
}

export const fill = (template: string, values: Record<string, string>) =>
  template.replace(/\{(\w+)\}/g, (whole, key: string) => values[key] ?? whole);
