import assert from "node:assert/strict";
import test from "node:test";

import { resolveOptionalSecret, resolveSecret } from "./envResolve";

test("resolveSecret prefers primary then alias", () => {
  assert.equal(
    resolveSecret({ THAMESLINK_TICKER_API_KEY: "a" }, "THAMESLINK_TICKER_API_KEY", ["THAMESLINK_TICKER_API_KEY"]),
    "a",
  );
  assert.equal(
    resolveSecret({ THAMESLINK_TICKER_API_KEY: "b" }, "THAMESLINK_TICKER_API_KEY", [
      "THAMESLINK_TICKER_API_KEY",
    ]),
    "b",
  );
});

test("resolveSecret throws when missing", () => {
  assert.throws(
    () => resolveSecret({}, "THAMESLINK_TICKER_API_KEY", ["THAMESLINK_TICKER_API_KEY"]),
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

test("resolveOptionalSecret returns undefined when unset or blank and prefers primary", () => {
  assert.equal(
    resolveOptionalSecret({}, "ALERT_WEBHOOK_URL", ["THAMESLINK_ALERT_WEBHOOK_URL"]),
    undefined,
  );
  assert.equal(
    resolveOptionalSecret({ ALERT_WEBHOOK_URL: "   " }, "ALERT_WEBHOOK_URL", [
      "THAMESLINK_ALERT_WEBHOOK_URL",
    ]),
    undefined,
  );
  assert.equal(
    resolveOptionalSecret(
      {
        ALERT_WEBHOOK_URL: "https://ntfy.sh/primary",
        THAMESLINK_ALERT_WEBHOOK_URL: "https://ntfy.sh/alias",
      },
      "ALERT_WEBHOOK_URL",
      ["THAMESLINK_ALERT_WEBHOOK_URL"],
    ),
    "https://ntfy.sh/primary",
  );
  assert.equal(
    resolveOptionalSecret({ THAMESLINK_ALERT_WEBHOOK_URL: "https://ntfy.sh/alias" }, "ALERT_WEBHOOK_URL", [
      "THAMESLINK_ALERT_WEBHOOK_URL",
    ]),
    "https://ntfy.sh/alias",
  );
});
