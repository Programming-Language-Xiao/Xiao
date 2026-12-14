/** Trusted-local rustc probe for obfuscated Runtime links; ordinary builds never call it. */
import { execFile } from "node:child_process";
import { mkdtemp, writeFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";

/** Parse ordered rustc linker tokens without exposing tool output in errors. */
export function parseNativeLibraries(text: string): string[] {
  const lines = text.split(/\r?\n/u).map((line) => /^\s*note: native-static-libs:\s*(.+)$/u.exec(line)).filter((line) => line !== null);
  if (lines.length !== 1) throw new Error("native library probe rejected");
  const libraries = lines[0]![1]!.trim().split(/\s+/u);
  if (libraries.length === 0 || libraries.some((token) => !token || !/^(?:-l[A-Za-z0-9_+.-]+|[A-Za-z0-9_+.-]+\.lib|\/defaultlib:[A-Za-z0-9_+.-]+)$/iu.test(token))) throw new Error("native library probe rejected");
  return libraries;
}

/** Execute the selected rustc on a disposable staticlib; always remove source and output. */
export async function probeNativeLibraries(rustc: string | null | undefined, triple: string, env: NodeJS.ProcessEnv, execute: typeof executeProbe = executeProbe): Promise<string[]> {
  if (!rustc) throw new Error("native library probe rejected");
  const directory = await mkdtemp(join(tmpdir(), "xiao-native-libs-"));
  try {
    const source = join(directory, "probe.rs");
    await writeFile(source, "pub fn xiao_native_library_probe() {}\n");
    const text = await execute(rustc, ["--crate-type=staticlib", "--print=native-static-libs", `--target=${triple}`, "-o", join(directory, "probe.a"), source], directory, env);
    return parseNativeLibraries(text);
  } finally { await rm(directory, { recursive: true, force: true }); }
}

/** Run the probe without a shell or raw third-party output in public errors. */
async function executeProbe(rustc: string, args: string[], directory: string, env: NodeJS.ProcessEnv): Promise<string> {
    return new Promise<string>((resolve, reject) => {
      execFile(rustc, args,
        { cwd: directory, env, windowsHide: true, timeout: 30000, maxBuffer: 1024 * 1024 },
        (error, stdout, stderr) => error ? reject(new Error("native library probe rejected")) : resolve(stdout + "\n" + stderr));
    });
}
