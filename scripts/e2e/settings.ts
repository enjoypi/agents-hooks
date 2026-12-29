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

export async function allowedVars(): Promise<(name: string) => boolean> {
  const hook = await parse<HookConfig>(`${import.meta.dir}/${config.hookConfig}`);
  const items = [...hook.env.allow, ...Object.keys(hook.env.forced), ...config.checkEnv.shellVars];
  return (name) => items.some((item) => (item.endsWith("*") ? name.startsWith(item.slice(0, -1)) : name === item));
}

export const fill = (template: string, values: Record<string, string>) =>
  template.replace(/\{(\w+)\}/g, (whole, key: string) => values[key] ?? whole);
