/** Git 摘要只消费 porcelain v2 头部，所有异常都降级。 */

import { expect, test } from "bun:test";
import { execFileSync, spawnSync } from "node:child_process";
import { mkdir, mkdtemp, readFile, rm, writeFile } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { pathToFileURL } from "node:url";

import { parseGitStatus, probeGitSummary } from "./git.ts";

const statusWithUpstream = "# branch.oid 123\n# branch.head main\n# branch.upstream origin/main\n# branch.ab +2 -1\n";

test("分支计数由单次 porcelain v2 查询得到，且每次提示符可重新探测", async () => {
  let requests = 0;
  const runStatus = async () => {
    requests += 1;
    return statusWithUpstream.replace("+2 -1", requests === 1 ? "+2 -1" : "+3 -0");
  };
  expect((await probeGitSummary(process.cwd(), { runStatus })).summary).toEqual({ branch: "main", ahead: 2, behind: 1 });
  expect((await probeGitSummary(process.cwd(), { runStatus })).summary).toEqual({ branch: "main", ahead: 3, behind: 0 });
  expect(requests).toBe(2);
});

test("无上游分支不捏造 +0/-0 计数", () => {
  expect(parseGitStatus("# branch.oid (initial)\n# branch.head dev\n")).toEqual({ branch: "dev", ahead: null, behind: null });
  expect(parseGitStatus("# branch.oid 123\n# branch.head (detached)\n")).toBeNull();
});

const gitCommand = process.platform === "win32" ? "cmd" : "git";
const gitArgs = (args: string[]) => process.platform === "win32" ? ["/c", "git", ...args] : args;
const gitAvailable = spawnSync(gitCommand, gitArgs(["--version"]), { windowsHide: true }).status === 0;

/**
 * `Bun.spawn` 自身的开销是**环境属性**，不是探测逻辑的问题：同一台机器上运行时
 * 开销会混淆“回归”与“环境”，因此本测试只隔离它，其余断言（探测结果、诊断、退出码）
 * 保持原样。
 *
 * 早先观察到 PATH 含 Git for Windows / MSYS2 的 `mingw64\bin` 时，spawn 子进程会从
 * 约 0.1 秒变成约 10 秒（本机实测 10262ms），故保留该时限放宽。2026-12-17 复测发现
 * 在 Bun 进程中直接 spawn `bun.exe`/`git.exe`/`where.exe` 也可能偶发阻塞约 10 秒，
 * 而经 `cmd.exe` 启动同样二进制约 0.1~0.2 秒（产品 `git.ts` 已在 Windows 改走 cmd）。
 * 因此测试夹具在 Windows 也经 cmd 启动冷子进程，避免运行时创建子进程的开销污染
 * 探测计时；被测子进程仍是全新进程，冷加载 `git.ts` 并首次调用 `probeGitSummary`。
 */
const isMingw64Bin = (entry: string) => entry.replace(/\\/g, "/").toLowerCase().endsWith("/mingw64/bin");
const pathHasMingw64Bin = (process.env.PATH ?? "")
  .split(process.platform === "win32" ? ";" : ":")
  .some(isMingw64Bin);
const spawnBudgetMs = pathHasMingw64Bin ? 20000 : 2000;

/** 探测子进程使用的 PATH：剔掉 `mingw64\bin`，避免探测本身再受它拖累。 */
const probePath = (process.env.PATH ?? "")
  .split(process.platform === "win32" ? ";" : ":")
  .filter((entry) => !isMingw64Bin(entry))
  .join(process.platform === "win32" ? ";" : ":");

test.skipIf(!gitAvailable)("冷进程首次探测及时返回真实无上游分支", async () => {
  const directory = await mkdtemp(join(tmpdir(), "xiao-git-untracked-"));
  try {
    execFileSync(gitCommand, gitArgs(["init", "-b", "main"]), { cwd: directory, windowsHide: true, stdio: "ignore" });
    const moduleUrl = pathToFileURL(join(import.meta.dir, "git.ts")).href;
    const scriptPath = join(directory, "probe.ts");
    await writeFile(scriptPath, `import { probeGitSummary } from ${JSON.stringify(moduleUrl)};\nconsole.log(JSON.stringify(await probeGitSummary(${JSON.stringify(directory)})));\n`, "utf8");
    const started = performance.now();
    const child = process.platform === "win32"
      ? Bun.spawn([process.env.ComSpec ?? "cmd.exe", "/d", "/s", "/c", process.execPath, scriptPath], {
        cwd: directory,
        env: { ...process.env, PATH: probePath },
        stdout: "pipe",
        stderr: "pipe",
      })
      : Bun.spawn([process.execPath, scriptPath], {
        cwd: directory,
        env: { ...process.env, PATH: probePath },
        stdout: "pipe",
        stderr: "pipe",
      });
    const deadline = setTimeout(() => child.kill(), spawnBudgetMs);
    try {
      const [exitCode, output, errors] = await Promise.all([
        child.exited, new Response(child.stdout).text(), new Response(child.stderr).text(),
      ]);
      expect(exitCode).toBe(0);
      expect(errors).toBe("");
      expect(performance.now() - started).toBeLessThan(spawnBudgetMs);
      expect(JSON.parse(output)).toMatchObject({ summary: { branch: "main", ahead: null, behind: null } });
    } finally {
      clearTimeout(deadline);
    }
    expect((await probeGitSummary(directory, { timeoutMs: spawnBudgetMs })).summary).toEqual({ branch: "main", ahead: null, behind: null });
    execFileSync(gitCommand, gitArgs(["-c", "user.name=Test", "-c", "user.email=test@example.org", "commit", "--allow-empty", "-m", "first"]), { cwd: directory, windowsHide: true, stdio: "ignore" });
    execFileSync(gitCommand, gitArgs(["checkout", "--detach", "HEAD"]), { cwd: directory, windowsHide: true, stdio: "ignore" });
    const detached = await probeGitSummary(directory, { timeoutMs: spawnBudgetMs });
    expect(detached.diagnostic?.reason).toBe("no-branch");
    expect(detached.summary).toBeNull();
  } finally {
    await rm(directory, { recursive: true, force: true });
  }
}, spawnBudgetMs + 10_000);


test("Git 缺失、非仓库和超时都保留可查询诊断，且超时不等待任务结束", async () => {
  const missing = await probeGitSummary(process.cwd(), { runStatus: async () => { throw Object.assign(new Error("missing"), { code: "ENOENT" }); } });
  expect(missing).toEqual({ summary: null, diagnostic: { code: "X11-REPL-GIT-001", reason: "unavailable" } });
  const notRepository = await probeGitSummary(process.cwd(), { runStatus: async () => {
    throw Object.assign(new Error("not a repository"), { stderr: "fatal: not a git repository" });
  } });
  expect(notRepository.diagnostic?.reason).toBe("not-repository");
  const started = Date.now();
  const timeout = await probeGitSummary(process.cwd(), { timeoutMs: 10, runStatus: () => new Promise(() => {}) });
  expect(timeout.diagnostic?.reason).toBe("timeout");
  expect(Date.now() - started).toBeLessThan(500);
});

/** 经 cmd 查询 PID 是否存活；本环境 Bun 直接 spawn 其它 .exe 或 process.kill 可能阻塞数秒。 */
const processAlive = (pid: number): boolean => {
  const result = spawnSync(process.env.ComSpec ?? "cmd.exe",
    ["/d", "/s", "/c", "tasklist", "/FI", `PID eq ${pid}`, "/FO", "CSV", "/NH"],
    { encoding: "utf8", windowsHide: true });
  return result.status === 0 && (result.stdout ?? "").includes(`",${pid}","`);
};

const waitForPid = async (pidFile: string, timeoutMs: number): Promise<number> => {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    try {
      const pid = Number((await readFile(pidFile, "utf8")).trim());
      if (Number.isInteger(pid) && pid > 0) return pid;
    } catch {}
    await new Promise((resolve) => setTimeout(resolve, 25));
  }
  throw new Error("模拟 git 子进程未写出 PID");
};

const waitForExit = async (pid: number, timeoutMs: number): Promise<boolean> => {
  const deadline = Date.now() + timeoutMs;
  while (Date.now() < deadline) {
    if (!processAlive(pid)) return true;
    await new Promise((resolve) => setTimeout(resolve, 100));
  }
  return !processAlive(pid);
};

/** Windows 下经 cmd 代理启动的假 git：先启动一个延迟子进程并写 PID，再由探针超时/限长终止。 */
const runFakeGitTreeCase = async (
  directory: string,
  pidFile: string,
  helperSource: (pidFile: string) => string,
  timeoutMs: number,
  expectedReason: "timeout" | "failed",
): Promise<void> => {
  const binDir = join(directory, "bin");
  const helperPath = join(binDir, "helper.ts");
  let pid: number | undefined;
  try {
    await mkdir(binDir);
    await writeFile(helperPath, helperSource(pidFile), "utf8");
    await writeFile(
      join(binDir, "git.cmd"),
      `@echo off\r\n"${process.execPath}" "${helperPath}"\r\n`,
      "utf8",
    );
    const probe = probeGitSummary(directory, {
      timeoutMs,
      env: { ...process.env, PATH: `${binDir};${probePath}` },
    });
    pid = await waitForPid(pidFile, timeoutMs + 2000);
    const result = await probe;
    expect(result.summary).toBeNull();
    expect(result.diagnostic?.reason).toBe(expectedReason);
    expect(await waitForExit(pid, 10_000)).toBe(true);
  } finally {
    if (pid === undefined) {
      try {
        const parsed = Number((await readFile(pidFile, "utf8")).trim());
        if (Number.isInteger(parsed) && parsed > 0) pid = parsed;
      } catch {}
    }
    if (pid !== undefined && processAlive(pid)) {
      spawnSync(process.env.ComSpec ?? "cmd.exe",
        ["/d", "/s", "/c", "taskkill", "/PID", String(pid), "/T", "/F"], { windowsHide: true, stdio: "ignore" });
    }
    await rm(directory, { recursive: true, force: true });
  }
};

test.skipIf(process.platform !== "win32")("Windows 探测超时经 cmd 代理时终止整棵进程树，不遗留孤儿", async () => {
  const directory = await mkdtemp(join(tmpdir(), "xiao-git-tree-timeout-"));
  await runFakeGitTreeCase(directory, join(directory, "helper.pid"),
    (pidFile) => `import { writeFileSync } from "node:fs";\nwriteFileSync(${JSON.stringify(pidFile)}, String(process.pid));\nsetInterval(() => {}, 1000);\n`,
    3000, "timeout");
}, 20_000);

test.skipIf(process.platform !== "win32")("Windows 输出超过 64KiB 上限时终止整棵进程树，不遗留孤儿", async () => {
  const directory = await mkdtemp(join(tmpdir(), "xiao-git-tree-limit-"));
  await runFakeGitTreeCase(directory, join(directory, "helper.pid"),
    (pidFile) => `import { writeFileSync } from "node:fs";\nwriteFileSync(${JSON.stringify(pidFile)}, String(process.pid));\nprocess.stdout.write("x".repeat(70 * 1024));\nsetInterval(() => {}, 1000);\n`,
    5000, "failed");
}, 20_000);
