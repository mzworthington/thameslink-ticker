import assert from "node:assert/strict";
import test from "node:test";

import { resolveWorkerArtifacts } from "./workerArtifacts.ts";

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
