/** Bind the probe's case ID to the actual CLI build request. */
import { ProtocolClient } from "../../../../../../cli/ts/src/protocol/client.ts";

const requestId = process.env.XIAO_R8_WIN_ROOTS_REQUEST_ID;
if (requestId === undefined || !/^build-[0-9a-f]{8}-roots-(64|64-hit|65)$/.test(requestId)) {
  throw new Error("Expected a Windows search-root build request ID");
}

const call = ProtocolClient.prototype.call;
let sentBuild = false;
ProtocolClient.prototype.call = function (request, signal) {
  if (request.type !== "build") return call.call(this, request, signal);
  if (sentBuild) throw new Error("Expected one build request per CLI process");
  sentBuild = true;
  return call.call(this, { ...request, request_id: requestId }, signal);
};
