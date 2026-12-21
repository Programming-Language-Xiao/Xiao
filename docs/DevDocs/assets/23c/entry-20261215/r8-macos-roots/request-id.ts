const requestId = process.env.XIAO_R8_MACOS_ROOTS_REQUEST_ID;
const source = process.env.XIAO_R8_MACOS_ROOTS_SOURCE;
if (!source || !requestId || !/^build-[0-9a-f]{12}-roots-(64(-hit)?|65)$/.test(requestId)) {
  throw new Error("Expected a macOS R8 search-root build request ID and source path");
}

const { ProtocolClient } = await import(source + "/cli/ts/src/protocol/client.ts") as
  typeof import("../../../../../../cli/ts/src/protocol/client.ts");
const call = ProtocolClient.prototype.call;
let sentBuild = false;
ProtocolClient.prototype.call = function (request, signal) {
  if (request.type !== "build") return call.call(this, request, signal);
  if (sentBuild) throw new Error("Expected one build request per CLI process");
  sentBuild = true;
  return call.call(this, { ...request, request_id: requestId }, signal);
};
