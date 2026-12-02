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
  assert.throws(
    () => resolveSecret({}, "RAILDATA_CONSUMER_KEY", ["THAMESLINK_RAILDATA_CONSUMER_KEY"]),
    /RAILDATA_CONSUMER_KEY/,
  );
});

test("resolveSecret resolves RAILDATA_CONSUMER_KEY primary and alias", () => {
  assert.equal(
    resolveSecret({ RAILDATA_CONSUMER_KEY: "rdm-key" }, "RAILDATA_CONSUMER_KEY", [
      "THAMESLINK_RAILDATA_CONSUMER_KEY",
    ]),
    "rdm-key",
  );
  assert.equal(
    resolveSecret({ THAMESLINK_RAILDATA_CONSUMER_KEY: "rdm-alias" }, "RAILDATA_CONSUMER_KEY", [
      "THAMESLINK_RAILDATA_CONSUMER_KEY",
    ]),
    "rdm-alias",
  );
});
