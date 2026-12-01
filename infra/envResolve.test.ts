import assert from "node:assert/strict";
import test from "node:test";

import { resolveSecret } from "./envResolve";

test("resolveSecret prefers primary then alias", () => {
  assert.equal(
    resolveSecret({ THAMESLINK_TICKER_API_KEY: "a" }, "THAMESLINK_TICKER_API_KEY", ["THAMESLINK_THAMESLINK_TICKER_API_KEY"]),
    "a",
  );
  assert.equal(
    resolveSecret({ THAMESLINK_THAMESLINK_TICKER_API_KEY: "b" }, "THAMESLINK_TICKER_API_KEY", [
      "THAMESLINK_THAMESLINK_TICKER_API_KEY",
    ]),
    "b",
  );
});

test("resolveSecret throws when missing", () => {
  assert.throws(
    () => resolveSecret({}, "THAMESLINK_TICKER_API_KEY", ["THAMESLINK_THAMESLINK_TICKER_API_KEY"]),
    /THAMESLINK_TICKER_API_KEY/,
  );
});
