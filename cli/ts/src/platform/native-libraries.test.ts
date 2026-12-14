/** Ordered native library probe and failure/cleanup contract. */
import { test, expect } from "bun:test";
import { parseNativeLibraries, probeNativeLibraries } from "./native-libraries.ts";

test("rustc tokens preserve order, duplicates and MSVC directives", () => {
  expect(parseNativeLibraries("note: native-static-libs: kernel32.lib ntdll.lib /defaultlib:msvcrt\n")).toEqual(["kernel32.lib", "ntdll.lib", "/defaultlib:msvcrt"]);
  expect(parseNativeLibraries("note: native-static-libs: -lc -lm -lc")).toEqual(["-lc", "-lm", "-lc"]);
  for (const text of ["embedded note: native-static-libs: -lc", "note: native-static-libs: -lc\nnote: native-static-libs: -lm", "", "native-static-libs: ", "native-static-libs: /nodefaultlib:x", "native-static-libs: @secret"]) expect(() => parseNativeLibraries(text)).toThrow();
});

test("fake rustc runner success/failure/empty and temporary cleanup", async () => {
  for (const mode of ["success", "failure", "empty"]) {
    let temporary = "";
    const runner = async (_rustc: string, args: string[], directory: string) => {
      temporary = directory;
      expect(await Bun.file(args.at(-1)!).text()).toContain("pub fn");
      expect(args).toContain("--target=unused-test-triple");
      if (mode === "failure") throw new Error("native library probe rejected");
      return mode === "success" ? "note: native-static-libs: -lc -lm" : "";
    };
    if (mode === "success") expect(await probeNativeLibraries("fake-rustc", "unused-test-triple", {}, runner)).toEqual(["-lc", "-lm"]);
    else await expect(probeNativeLibraries("fake-rustc", "unused-test-triple", {}, runner)).rejects.toThrow();
    expect(await import("node:fs/promises").then(({ stat }) => stat(temporary).then(() => true, () => false))).toBe(false);
  }
  await expect(probeNativeLibraries(null, "unused", {})).rejects.toThrow();
});
