/** Bind the evidence probe's build ID before sending the CLI protocol request. */

import { ProtocolClient } from "../../../../../../cli/ts/src/protocol/client.ts";

const requestId = process.env.XIAO_R8_INVENTORY_REQUEST_ID;
if (requestId === undefined || !/^build-[0-9a-f]{8}-[a-z]+(?:-[a-z]+)+$/.test(requestId)) {
  throw new Error("Missing or invalid Windows inventory build request ID");
}

const call = ProtocolClient.prototype.call;
let sentBuild = false;
ProtocolClient.prototype.call = function (request, signal) {
  if (request.type !== "build") return call.call(this, request, signal);
  if (sentBuild) throw new Error("Expected one build request per CLI process");
  sentBuild = true;
  return call.call(this, { ...request, request_id: requestId }, signal);
};
