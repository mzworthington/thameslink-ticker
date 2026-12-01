import * as path from "node:path";

import * as cloudflare from "@pulumi/cloudflare";
import * as pulumi from "@pulumi/pulumi";

import { resolveSecret } from "./envResolve";
import { resolveWorkerArtifacts } from "./workerArtifacts";
import { zoneLookupArgs } from "./zoneLookup";

const config = new pulumi.Config();
const accountId = resolveSecret(process.env, "CLOUDFLARE_ACCOUNT_ID");
const zoneName = config.get("zoneName") ?? "mzworthington.co.uk";
const hostname = config.get("hostname") ?? "thameslink-ticker.mzworthington.co.uk";
const workerName = config.get("workerName") ?? "thameslink-ticker";

// Worker binding stays `TICKER_API_KEY`; Bitwarden may store `THAMESLINK_TICKER_API_KEY`.
const tickerApiKey = pulumi.secret(
  resolveSecret(process.env, "TICKER_API_KEY", ["THAMESLINK_TICKER_API_KEY"]),
);

const workerBuildDir = path.resolve(process.cwd(), "../crates/ticker-worker/build");
const artifacts = resolveWorkerArtifacts({
  shimPath: path.join(workerBuildDir, "index.js"),
  wasmPath: path.join(workerBuildDir, "index_bg.wasm"),
});

const zone = cloudflare.getZoneOutput(zoneLookupArgs(zoneName));

const workerScript = new cloudflare.WorkersScript("thameslink-ticker-worker", {
  accountId,
  scriptName: workerName,
  content: artifacts.shimContent,
  mainModule: "index.js",
  contentType: "application/javascript+module",
  compatibilityDate: "2026-11-01",
  files: {
    "index_bg.wasm": {
      contentBase64: artifacts.wasmBytes.toString("base64"),
      contentType: "application/wasm",
    },
  },
  // Analytics Engine binding lands with MZW-219 once AE is enabled on the account.
  bindings: [{ name: "TICKER_API_KEY", type: "secret_text", text: tickerApiKey }],
});

const workerDomain = new cloudflare.WorkersCustomDomain("thameslink-ticker-domain", {
  accountId,
  zoneId: zone.zoneId,
  zoneName,
  hostname,
  service: workerScript.scriptName,
});

export const endpointUrl = pulumi.interpolate`https://${workerDomain.hostname}`;
export const workerScriptName = workerScript.scriptName;
