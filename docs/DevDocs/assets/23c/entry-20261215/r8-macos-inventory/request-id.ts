import { ProtocolClient } from "./src/protocol/client.ts";

const requestId = process.env.XIAO_R8_MACOS_REQUEST_ID;
if (requestId === undefined ||
    !/^build-[0-9a-f]{12}-(baseline-(miss|hit)|inventory-(entries|depth|bytes))$/.test(requestId)) {
  throw new Error("Expected a macOS R8 inventory build request ID");
}

const call = ProtocolClient.prototype.call;
let sentBuild = false;
ProtocolClient.prototype.call = function (request, signal) {
  if (request.type !== "build") return call.call(this, request, signal);
  if (sentBuild) throw new Error("Expected one build request per CLI process");
  sentBuild = true;
  return call.call(this, { ...request, request_id: requestId }, signal);
};
