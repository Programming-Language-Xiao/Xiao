/** 使用真实 Bun 服务端和 Xiao VM 运行 WebSocket 回环互操作。 */

import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { runCoreSource } from "../../../cli/ts/src/protocol/client.ts";

const repo = new URL("../../../", import.meta.url);
const fixtures = new URL("tests/fixtures/docs/websocket/", repo);
const client = await Bun.file(new URL("client.xiao.txt", fixtures)).text();
const golden = (await Bun.file(new URL("client.stdout", fixtures)).text()).replaceAll("\r\n", "\n");
const suffix = process.platform === "win32" ? ".exe" : "";
const core = Bun.argv[2] ? resolve(Bun.argv[2]) : fileURLToPath(new URL("core/rust/target/debug/xiao-core" + suffix, repo));
const fragmentedText = "x".repeat(65_535) + "中";

const closes = new Map<string, [number, string]>();
const server = Bun.serve<string>({
  hostname: "127.0.0.1",
  port: 0,
  /** 只接纳本门禁声明的回环路径。 */
  fetch(request, server) {
    const path = new URL(request.url).pathname;
    if (["/std", "/stdlib", "/fragment", "/peer-close"].includes(path) && server.upgrade(request, { data: path })) {
      return;
    }
    return new Response(null, { status: 400 });
  },
  websocket: {
    /** 在主动关闭场景先向 Xiao 发送 Ping。 */
    open(socket) {
      if (socket.data === "/peer-close") socket.ping("p");
    },
    /** 回显短消息，或确认 Bun 重组出的完整分片文本。 */
    message(socket, message) {
      if (socket.data === "/fragment") {
        // Bun 合并入站分片。确认完整消息后回短文本，保留客户端 64 KiB 单帧上限。
        socket.send(message === fragmentedText ? "中" : "unexpected message");
        return;
      }
      socket.send(message);
    },
    /** 确认 Xiao 的自动 Pong 载荷后发起带原因的 Close。 */
    pong(socket, payload) {
      if (socket.data === "/peer-close") {
        if (payload.toString() === "p") socket.close(4001, "ok");
        else socket.close(4002, "unexpected pong");
      }
    },
    /** 保存 Bun 从对端关闭握手观察到的状态码和原因。 */
    close(socket, code, reason) {
      closes.set(socket.data, [code, reason]);
    },
  },
});

/** 对照 VM 输出、规范模块身份和服务端关闭结果。 */
async function check(path: string, source: string, output: string, close: [number, string]) {
  const { response, stderr } = await runCoreSource(source, {
    cwd: fileURLToPath(repo),
    overridePath: core,
    spawnProcess: (bin, options) => spawn(bin, [], { ...options, stdio: "pipe", windowsHide: true, timeout: 15_000 }),
    capabilities: 0x12c,
    timeoutMs: 8_000,
    arguments: { program_name: "websocket-interop", argv: ["ws://127.0.0.1:" + server.port + path] },
  });
  assert.equal(response.type, "result", JSON.stringify(response));
  assert.equal(response.exit_code, 0, JSON.stringify(response.report));
  assert.equal(stderr, "");
  const events = response.events as Array<{ kind: string; data: { module?: string; text?: string } }>;
  assert.equal(events.filter(event => event.kind === "module_loaded" && event.data.module === "stdlib.websocket").length, 1);
  assert.equal(events.filter(event => event.kind === "intrinsic_output").map(event => event.data.text).join(""), output);
  const deadline = performance.now() + 2000;
  while (!closes.has(path) && performance.now() < deadline) await Bun.sleep(5);
  assert.deepEqual(closes.get(path), close);
  console.log("WebSocket Bun 回环 " + path + " 通过");
}

try {
  for (const alias of ["std", "stdlib"]) {
    await check("/" + alias, client.replace("std.websocket", alias + ".websocket"), golden, [1000, ""]);
  }
  await check("/fragment", `
import std.websocket as ws
from std.args import argv
from std.text import repeat

client = ws.connect(argv()[0], 3000)
try
    ws.send_text(client, repeat("x", 65535) + "中", 3000)
    message = ws.receive(client, 3000)
    print(message[0])
    print(len(message) - 1)
    print(message[1])
    print(message[2])
    print(message[3])
finally
    ws.close(client, 3000)
`, "1\n3\n228\n184\n173\n", [1000, ""]);
  await check("/peer-close", `
import std.websocket as ws
from std.args import argv

client = ws.connect(argv()[0], 3000)
try
    ping = ws.receive(client, 3000)
    print(ping[0])
    print(ping[1])
    closed = ws.receive(client, 3000)
    print(closed[0])
    print(256 * closed[1] + closed[2])
    print(closed[3])
    print(closed[4])
finally
    ws.close(client, 3000)
`, "9\n112\n8\n4001\n111\n107\n", [4001, "ok"]);
} finally {
  await server.stop(true);
}
