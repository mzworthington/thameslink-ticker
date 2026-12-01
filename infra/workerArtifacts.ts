import * as fs from "node:fs";

export type WorkerArtifactPaths = {
  shimPath: string;
  wasmPath: string;
};

export type WorkerArtifacts = {
  shimContent: string;
  wasmBytes: Buffer;
};

/** Read workers-rs build outputs or fail with a clear operator message. */
export function resolveWorkerArtifacts(paths: WorkerArtifactPaths): WorkerArtifacts {
  if (!fs.existsSync(paths.shimPath) || !fs.existsSync(paths.wasmPath)) {
    throw new Error(
      `Worker build missing (expected build/index.js + build/index_bg.wasm). Run: cd crates/ticker-worker && worker-build --release`,
    );
  }
  return {
    shimContent: fs.readFileSync(paths.shimPath, "utf8"),
    wasmBytes: fs.readFileSync(paths.wasmPath),
  };
}
