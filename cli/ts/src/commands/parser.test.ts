/** CLI 参数解析的稳定命令面回归。 */

import { describe, expect, test } from "bun:test";

import { CliArgumentError, helpText, parseArguments } from "./parser.ts";

describe("xiao 命令解析", () => {
  test("同步模式互斥，install/i 共享命令形状", () => {
    expect(parseArguments(["sync", "--keep-extra", "--frozen"])).toMatchObject({ kind: "sync", keepExtra: true, frozen: true, locked: false });
    expect(parseArguments(["i"])).toEqual(parseArguments(["install"]));
    expect(parseArguments(["install", "./project"])).toEqual(parseArguments(["i", "./project"]));
    expect(parseArguments(["--json", "i", "./project/config.xiao"])).toMatchObject({ kind: "install", project: "./project/config.xiao", options: { json: true } });
    for (const argumentsList of [["sync", "--locked", "--frozen"], ["sync", "--unknown"], ["i", "--locked"], ["i", "one", "two"], ["install", ""], ["sync", "--locked", "--locked"]]) {
      expect(() => parseArguments(argumentsList)).toThrow(CliArgumentError);
    }
  });

  test("锁定与依赖编辑命令的参数边界", () => {
    expect(parseArguments(["lock"])).toMatchObject({ kind: "lock" });
    expect(parseArguments(["update"])).toMatchObject({ kind: "update" });
    expect(parseArguments(["add", "lib", "--path", "../lib", "--version", "1.2", "--dev"])).toMatchObject({
      kind: "add", packageName: "lib", path: "../lib", version: "1.2", dev: true,
    });
    expect(parseArguments(["remove", "lib", "--dev"])).toMatchObject({ kind: "remove", packageName: "lib", dev: true });
    for (const args of [["lock", "lib"], ["update", "--frozen"], ["add", "lib"], ["add", "lib", "--path"], ["add", "lib", "--path", "one", "--path", "two"], ["remove", "lib", "--version", "1"]]) {
      expect(() => parseArguments(args)).toThrow(CliArgumentError);
    }
  });

  test("支持 run、源码快捷方式和全局输出选项", () => {
    expect(parseArguments(["run", "main.xiao", "--json"]).kind).toBe("run");
    expect(parseArguments(["run", "main.xiaoc", "--json"])).toMatchObject({ kind: "run", file: "main.xiaoc" });
    expect(parseArguments(["main.xiao", "--color=always"]).kind).toBe("run");
    expect(parseArguments(["config", "--global", "CLI.git.summary", "true"]).kind).toBe("config");
    expect(parseArguments(["run", "--help"]).kind).toBe("help");
    const debugRun = parseArguments(["run", "main.xiao", "-debug"]);
    expect(debugRun.kind).toBe("run");
    expect(debugRun.kind === "run" && debugRun.options.debug).toBe(true);
  });

  test("两种归档运行形式及选项顺序保持同一命令", () => {
    expect(parseArguments(["-xar", "app.xar"])).toMatchObject({ kind: "xar", file: "app.xar" });
    expect(parseArguments(["run", "-xar", "app.xar", "-debug"])).toMatchObject({ kind: "xar", file: "app.xar", options: { debug: true } });
    expect(parseArguments(["app.xar", "-xar"])).toMatchObject({ kind: "xar", file: "app.xar" });
    for (const args of [["-xar"], ["-xar", "a.xiao"], ["-xar", "a.xar", "b.xar"]]) {
      expect(() => parseArguments(args)).toThrow(CliArgumentError);
    }
  });

  test("仅解析首个 -- 前的启动选项", () => {
    for (const launch of [["run", "./main.xiao"], ["run", "./main.xiaoc"], ["-xar", "./main.xar"]]) {
      expect(parseArguments([...launch, "--", "", "--help", "--json", "--", "a b", "a b"])).toMatchObject({
        file: launch[1],
        applicationArguments: ["", "--help", "--json", "--", "a b", "a b"],
        options: { json: false, debug: false },
      });
    }
    expect(parseArguments(["run", "./main.xiao", "--"])).toMatchObject({ applicationArguments: [] });
  });

  test("环境授权与优化、应用参数共存，并在两种语言的帮助中列出", () => {
    expect(parseArguments(["run", "main.xiao", "--", "--allow-environment"])).toMatchObject({
      allowEnvironment: false, applicationArguments: ["--allow-environment"],
    });
    expect(parseArguments(["run", "--allow-environment", "main.xiao", "-O2", "--", "--allow-environment", "a b"])).toMatchObject({
      allowEnvironment: true, optimizationLevel: 2, applicationArguments: ["--allow-environment", "a b"],
    });
    expect(parseArguments(["build", "main.xiao"])).toMatchObject({ allowEnvironment: false });
    expect(parseArguments(["build", "main.xiao", "--allow-environment", "-o", "app"])).toMatchObject({
      allowEnvironment: true, output: "app",
    });
    for (const locale of ["zh-CN", "en-US"] as const) {
      expect(helpText(locale)).toMatch(/xiao run <file\.xiao\|file\.xiaoc>[^\n]*\[--allow-environment\]/u);
      expect(helpText(locale)).toMatch(/xiao build -o[^\n]*\[--allow-environment\]/u);
    }
  });

  test("单行 REPL 与多行文件入口互不混淆", () => {
    expect(parseArguments([]).kind).toBe("repl");
    expect(parseArguments(["--inLF"])).toMatchObject({ kind: "repl", multiline: true });
    expect(parseArguments(["--inLF", "file.xiao"])).toMatchObject({ kind: "repl", multiline: true, file: "file.xiao" });
    expect(() => parseArguments(["--inLF", "file.txt"])).toThrow("X11-CLI-SAVE-001");
    expect(() => parseArguments(["--inLF", "a.xiao", "b.xiao"])).toThrow(CliArgumentError);
    expect(parseArguments(["test"]).kind).toBe("test");
    expect(parseArguments(["build", "main.xiao"]).kind).toBe("build");
    expect(parseArguments(["-debug"]).kind).toBe("repl");
  });

  test("五个入口在没有显式参数时统一保留 O0 缺省", () => {
    const commands = [
      parseArguments(["run", "main.xiao"]),
      parseArguments(["main.xiao"]),
      parseArguments([]),
      parseArguments(["build", "main.xiao"]),
      parseArguments(["build", "-xar", "main.xiao"]),
    ];
    for (const command of commands) {
      expect("optimizationLevel" in command && command.optimizationLevel).toBe(0);
    }
    expect(parseArguments(["run", "main.xiao", "-O2"])).toMatchObject({ optimizationLevel: 2, optimizationExplicit: true });
    expect(parseArguments(["main.xiao", "-O1"])).toMatchObject({ kind: "run", optimizationLevel: 1, optimizationExplicit: true });
    expect(parseArguments(["-xar", "app.xar", "-O3"])).toMatchObject({ optimizationLevel: 3, optimizationExplicit: true });
    for (const argument of ["-Ox", "-O4", "-O10"]) {
      expect(() => parseArguments(["build", "main.xiao", argument])).toThrow("X11-CLI-OPT-001");
    }
  });

  test("build 默认产物、LLVM 输出和优化级别保持冻结", () => {
    const command = parseArguments(["build", "src/main.xiao", "--emit-llvm", "out/main.ll", "-debug"]);
    expect(command).toMatchObject({ kind: "build", file: "src/main.xiao", llvmIrOutput: "out/main.ll" });
    if (command.kind === "build") {
      expect(command.output).toMatch(/(?:^|[\\/])build[\\/]main(?:\.exe)?$/u);
      expect(command.optimizationLevel).toBe(0);
      expect(command.options.debug).toBe(true);
    }
    expect(parseArguments(["build", "main.xiao", "-O1"])).toMatchObject({ kind: "build", optimizationLevel: 1, optimizationExplicit: true });
  });

  test("build -xar 默认同目录输出且拒绝原生输出选项与重复开关", () => {
    expect(parseArguments(["build", "-xar", "src/main.xiao"])).toMatchObject({ kind: "build", xar: true, output: "src/main.xar" });
    expect(parseArguments(["build", "-xar", "config.xiao", "-o", "release/app.xar", "-O3"])).toMatchObject({ output: "release/app.xar", optimizationLevel: 3 });
    expect(() => parseArguments(["build", "-xar", "main.xiao", "--emit-llvm", "main.ll"])).toThrow("X11-CLI-ARG-001");
    expect(() => parseArguments(["build", "-xar", "-xar", "main.xiao"])).toThrow("X11-CLI-ARG-001");
  });

  test("环境命令解析默认名、显式名、Shell 和取消激活", () => {
    expect(parseArguments(["venv"])).toMatchObject({ kind: "venv" });
    expect(parseArguments(["venv", "dev", "--color=never"])).toMatchObject({ kind: "venv", name: "dev" });
    expect(parseArguments(["shell-init", "bash"])).toMatchObject({ kind: "shell-init", shell: "bash" });
    expect(parseArguments(["shell-init", "zsh"])).toMatchObject({ kind: "shell-init", shell: "zsh", action: "print" });
    expect(parseArguments(["shell-init", "fish", "--install"])).toMatchObject({ kind: "shell-init", shell: "fish", action: "install" });
    expect(parseArguments(["shell-init", "bash", "--uninstall", "--profile", "/tmp/profile"])).toMatchObject({ kind: "shell-init", action: "uninstall", profile: "/tmp/profile" });
    expect(parseArguments(["shell-init", "pwsh"])).toMatchObject({ kind: "shell-init", shell: "powershell" });
    expect(parseArguments(["shell-init", "cmd.exe"])).toMatchObject({ kind: "shell-init", shell: "cmd" });
    expect(parseArguments(["deactivate"])).toMatchObject({ kind: "deactivate" });
    expect(() => parseArguments(["venv", "one", "two"])).toThrow(CliArgumentError);
    expect(() => parseArguments(["shell-init", "unknown"])).toThrow("X11-CLI-SHELL-001");
    expect(() => parseArguments(["shell-init", "cmd", "--install"])).toThrow("X11-CLI-SHELL-002");
    for (const args of [["shell-init", "bash", "--install", "--uninstall"], ["shell-init", "fish", "--profile", "/tmp/profile"], ["shell-init", "zsh", "--install", "--install"], ["shell-init", "bash", "--install", "--profile"], ["shell-init", "fish", "--wat"]]) {
      expect(() => parseArguments(args)).toThrow(CliArgumentError);
    }
    expect(() => parseArguments(["deactivate", "dev"])).toThrow(CliArgumentError);
  });

  test("非法参数不依赖本地化文本判断", () => {
    expect(() => parseArguments(["run"])).toThrow(CliArgumentError);
    expect(() => parseArguments(["--color=rainbow"])).toThrow("X11-CLI-ARG-001");
    expect(() => parseArguments(["config", "unknown.path", "true"])).not.toThrow();
  });

  test("18B 只新增 verify/cache 顶层命令", () => {
    expect(parseArguments(["verify", "main.xiaoc", "--detail"])).toMatchObject({ kind: "verify", file: "main.xiaoc", detail: true });
    expect(parseArguments(["verify", "release/app.exe", "--detail"])).toMatchObject({ kind: "verify", file: "release/app.exe", detail: true });
    expect(parseArguments(["verify", "release/app"])).toMatchObject({ kind: "verify", file: "release/app" });
    expect(parseArguments(["cache", "clean"])).toMatchObject({ kind: "cache", action: "clean", apply: false });
    expect(parseArguments(["cache", "clean", "--apply"])).toMatchObject({ kind: "cache", action: "clean", apply: true });
    expect(parseArguments(["cache", "clean", "--project", "./demo", "--archive", "demo.xar", "--archive", "extra.xar", "--reference", "a".repeat(64)])).toMatchObject({
      kind: "cache", action: "clean", projectPath: "./demo", archivePaths: ["demo.xar", "extra.xar"], references: ["a".repeat(64)],
    });
    expect(() => parseArguments(["verify", "main.xiao"])).toThrow("X11-CLI-ARG-001");
    expect(() => parseArguments(["cache", "list", "--apply"])).toThrow("X11-CLI-ARG-001");
    expect(() => parseArguments(["cache", "list", "--project", "./demo"])).toThrow("X11-CLI-ARG-001");
  });

  test("18C 文件关联动作和非交互详细选项保持稳定", () => {
    expect(parseArguments(["--json", "--non-interactive", "--verbose", "association", "install", "--platform=linux", "--xiao", "/opt/xiao"])).toMatchObject({
      kind: "association",
      action: "install",
      platform: "linux",
      executable: "/opt/xiao",
      options: { json: true, nonInteractive: true, verbose: true },
    });
    expect(parseArguments(["file-association", "check"]).kind).toBe("association");
    for (const args of [["association"], ["association", "install", "install"], ["association", "install", "--platform=freebsd"]]) {
      expect(() => parseArguments(args)).toThrow(CliArgumentError);
    }
  });
});


describe("23B obfuscation parser", () => {
  test("rejects auxiliary IR before filesystem or tool access", () => {
    for (const target of ["existing-directory", "readonly/output.ll"]) {
      expect(() => parseArguments(["build", "main.xiao", "-fla", "--emit-llvm", target])).toThrow("X11-CLI-OBF-009");
    }
  });
  test("normalizes every nonempty set, order and repetitions at all O levels", () => {
    const passes = ["sub", "bcf", "fla"];
    for (let mask = 1; mask < 8; mask += 1) for (let level = 0; level < 4; level += 1) {
      const selected = passes.filter((_, i) => (mask & (1 << i)) !== 0);
      const args = [...selected].reverse().flatMap((p) => [`-${p}`, `-${p}`]);
      expect(parseArguments(["build", "main.xiao", `-O${level}`, ...args, "--obf-seed=18446744073709551615"])).toMatchObject({
        obfuscation: { schema_version: 1, passes: selected, seed: "18446744073709551615" }, optimizationLevel: level,
      });
    }
    expect(parseArguments(["build", "main.xiao", "-sub"])).toMatchObject({ obfuscation: { seed: "1" } });
    expect(parseArguments(["build", "main.xiao", "-sub", "--obf-seed", "00000000000000000000001"])).toMatchObject({ obfuscation: { seed: "1" } });
    expect(parseArguments(["build", "main.xiao"])).not.toHaveProperty("obfuscation");
  });
  test("rejects seed boundaries and non-native requests without leaking values", () => {
    for (const seed of ["0", "-1", "18446744073709551616", "1.5", "0xff", "secret-seed"]) {
      expect(() => parseArguments(["build", "main.xiao", "-sub", `--obf-seed=${seed}`])).toThrow("X11-CLI-OBF-001");
    }
    for (const args of [["run", "main.xiao", "-sub"], ["test", "-fla"], ["build", "-xar", "main.xiao", "-bcf"], ["build", "main.xiaoc", "-sub"], ["build", "main.xiao", "--obf-seed=1"]]) {
      expect(() => parseArguments(args)).toThrow("X11-CLI-OBF-001");
    }
    expect(parseArguments(["run", "main.xiao", "--", "-sub"])).toMatchObject({ applicationArguments: ["-sub"] });
    for (const argument of ["-FLA", "-sub=true", "-bcfsub", "--fla", "--obf-seed-secret"]) {
      expect(() => parseArguments(["build", "main.xiao", argument])).toThrow("X11-CLI-OBF-001");
    }
    for (const args of [["-sub"], ["--inLF", "-fla"], ["build", "main.xar", "-fla"], ["build", "main.xiao", "-sub", "--obf-seed=1", "--obf-seed", "2"]]) {
      expect(() => parseArguments(args)).toThrow("X11-CLI-OBF-001");
    }
    expect(parseArguments(["build", "--help", "--obf-seed=secret"])).toMatchObject({ kind: "help" });
    expect(helpText()).toContain("--obf-seed");
    expect(helpText("en-US")).toContain("--obf-seed");
  });
});


test("crypto 授权限定入口、不可重复且不吞应用参数", () => {
  for (const launch of [["run", "main.xiao"], ["run", "main.xiaoc"], ["main.xiao"], ["run", "-xar", "main.xar"], ["-xar", "main.xar"], ["build", "main.xiao"]]) {
    expect(parseArguments(launch)).toMatchObject({ allowEnvironment: false, allowCrypto: false });
    expect(parseArguments([...launch, "--allow-crypto"])).toMatchObject({ allowEnvironment: false, allowCrypto: true });
    expect(parseArguments([...launch, "--allow-crypto", "--allow-environment"])).toMatchObject({ allowEnvironment: true, allowCrypto: true });
    expect(() => parseArguments([...launch, "--allow-crypto", "--allow-crypto"])).toThrow(CliArgumentError);
    expect(() => parseArguments([...launch, "--allow-crypto=yes"])).toThrow(CliArgumentError);
  }
  expect(() => parseArguments(["build", "-xar", "main.xiao", "--allow-crypto"])).toThrow("xiao run -xar");
  for (const args of [["test"], ["verify", "main.xiaoc"], ["lock"], ["config", "key", "value"]]) {
    expect(() => parseArguments([...args, "--allow-crypto"])).toThrow(CliArgumentError);
  }
  expect(parseArguments(["run", "main.xiao", "--", "--allow-crypto", "--allow-crypto"])).toMatchObject({ allowCrypto: false, applicationArguments: ["--allow-crypto", "--allow-crypto"] });
  expect(helpText()).toContain("--allow-crypto");
  expect(helpText("en-US")).toContain("--allow-crypto");
});
