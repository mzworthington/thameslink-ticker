import * as path from "node:path";
import { fileURLToPath } from "node:url";

import * as cloudflare from "@pulumi/cloudflare";
import * as pulumi from "@pulumi/pulumi";

import { resolveWorkerArtifacts } from "./workerArtifacts.js";
import { zoneLookupArgs } from "./zoneLookup.js";

const config = new pulumi.Config();
const accountId = requireEnv("CLOUDFLARE_ACCOUNT_ID");
const zoneName = config.get("zoneName") ?? "mzworthington.co.uk";
const hostname = config.get("hostname") ?? "thameslink-ticker.mzworthington.co.uk";
const workerName = config.get("workerName") ?? "thameslink-ticker";

const rttUser = pulumi.secret(requireEnv("RTT_USER"));
const rttPass = pulumi.secret(requireEnv("RTT_PASS"));
const tickerApiKey = pulumi.secret(requireEnv("TICKER_API_KEY"));

function requireEnv(name: string): string {
  const val = process.env[name];
  if (!val) {
    throw new Error(`Missing required environment variable ${name} (hydrate via bws)`);
  }
  return val;
}

const __dirname = path.dirname(fileURLToPath(import.meta.url));
const workerBuildDir = path.resolve(__dirname, "../crates/ticker-worker/build");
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
  bindings: [
    { name: "RTT_USER", type: "secret_text", text: rttUser },
    { name: "RTT_PASS", type: "secret_text", text: rttPass },
    { name: "TICKER_API_KEY", type: "secret_text", text: tickerApiKey },
    {
      name: "ANALYTICS",
      type: "analytics_engine",
      dataset: "thameslink_ticker_events",
    },
  ],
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
