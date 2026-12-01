import assert from "node:assert/strict";
import test from "node:test";

import { resolveWorkerArtifacts } from "./workerArtifacts.js";
import { zoneLookupArgs } from "./zoneLookup.js";

test("resolveWorkerArtifacts requires shim and wasm", () => {
  assert.throws(
    () =>
      resolveWorkerArtifacts({
        shimPath: "/tmp/does-not-exist-shim.mjs",
        wasmPath: "/tmp/does-not-exist.wasm",
      }),
    /Worker build missing/,
  );
});

test("zoneLookupArgs filters by zone name for getZone", () => {
  assert.deepEqual(zoneLookupArgs("mzworthington.co.uk"), {
    filter: { name: "mzworthington.co.uk" },
  });
});
