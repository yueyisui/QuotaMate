import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { createRequire } from "node:module";
import { test } from "node:test";
import { pathToFileURL } from "node:url";
import { createElement } from "react";
import { renderToStaticMarkup } from "react-dom/server";
import ts from "typescript";

const dataUrl = (code) => `data:text/javascript;base64,${Buffer.from(code).toString("base64")}`;
const compile = (file) => ts.transpileModule(readFileSync(new URL(file, import.meta.url), "utf8"), {
  compilerOptions: { module: ts.ModuleKind.ESNext, target: ts.ScriptTarget.ES2020, jsx: ts.JsxEmit.ReactJSX },
}).outputText;
const require = createRequire(import.meta.url);
const jsxRuntime = pathToFileURL(require.resolve("react/jsx-runtime")).href;
const i18nUrl = dataUrl(compile("../src/i18n.ts"));
const helperUrl = dataUrl(compile("../src/services/antigravity.ts"));
const usageCardUrl = dataUrl(compile("../src/components/UsageCard.tsx")
  .replaceAll('"../i18n"', JSON.stringify(i18nUrl))
  .replaceAll('"react/jsx-runtime"', JSON.stringify(jsxRuntime)));
const componentUrl = dataUrl(compile("../src/components/AntigravityQuota.tsx")
  .replaceAll('"../i18n"', JSON.stringify(i18nUrl))
  .replaceAll('"../services/antigravity"', JSON.stringify(helperUrl))
  .replaceAll('"./UsageCard"', JSON.stringify(usageCardUrl))
  .replaceAll('"react/jsx-runtime"', JSON.stringify(jsxRuntime)));
const { knownQuotaPercent, geminiWindows, geminiQuota, geminiEnergy } = await import(helperUrl);
const { AntigravityQuota, antigravityMessage } = await import(componentUrl);
const quota = (modelId, remainingPercent, extra = {}) => ({
  modelId, modelLabel: modelId, remainingPercent, resetAt: null, resetDescription: null, ...extra,
});
const usage = (quotas = [], extra = {}) => ({
  quotas, accountLabel: null, planType: null, lastUpdated: null,
  status: "available", errorCode: null, error: null, ...extra,
});
const config = { language: "en", showResetCountdown: true, antigravityEnabled: true };
const render = (snapshot, changes = {}) => renderToStaticMarkup(createElement(AntigravityQuota, {
  usage: snapshot, config: { ...config, ...changes },
}));

test("Gemini summary uses the lowest known Gemini quota, excluding Claude", () => {
  const snapshot = usage([quota("gemini-pro", 70), quota("Claude", 0), quota("gemini-flash", 40)]);
  const original = structuredClone(snapshot);
  assert.equal(geminiQuota(snapshot).modelId, "gemini-flash");
  assert.equal(geminiEnergy(snapshot), 40);
  assert.deepEqual(snapshot, original);
});

test("Gemini recognition accepts labels as well as model IDs", () => {
  const snapshot = usage([quota("internal-model-id", 27, { modelLabel: "Google Gemini Pro" })]);
  assert.equal(geminiEnergy(snapshot), 27);
});

test("Gemini windows show ordinary 5h then weekly and exclude other allowances", () => {
  const snapshot = usage([
    quota("group-1/third-party-weekly", 10, { modelLabel: "Claude and GPT models · Weekly" }),
    quota("group-0/gemini-weekly", 28, { modelLabel: "Gemini Models · Weekly Limit Remaining", windowMinutes: 10080 }),
    quota("group-2/gemini-argon-weekly", 1, { modelLabel: "Gemini Argon · Weekly", windowMinutes: 10080 }),
    quota("group-3/gemini-image-session", 2, { modelLabel: "Gemini Image · Session", windowMinutes: 300 }),
    quota("group-0/gemini-session", 49, { modelLabel: "Gemini Models · Five Hour Limit Remaining", windowMinutes: 300 }),
  ]);
  assert.deepEqual(geminiWindows(snapshot).map(({ key, shortLabel, quota }) => [key, shortLabel, quota.remainingPercent]), [
    ["fiveHour", "5h", 49], ["weekly", "W", 28],
  ]);
  assert.equal(geminiEnergy(snapshot), 28);
});

test("weekly-only and missing periods stay absent regardless of plan name", () => {
  const snapshot = usage([quota("gemini-weekly", 68)], { planType: "Pro" });
  assert.deepEqual(geminiWindows(snapshot).map((window) => window.shortLabel), ["W"]);
  assert.deepEqual(geminiWindows(usage([quota("gemini-pro", 30)], { planType: "Ultra" })), []);
  assert.deepEqual(geminiWindows(usage([quota("gemini-pro", 30, { resetAt: 1796270400 })])), []);
});

test("explicit cadence is accepted only for a generic Gemini pool", () => {
  assert.equal(geminiWindows(usage([quota("opaque-pool", 55, { modelLabel: "Gemini Models", windowMinutes: 300 })]))[0].key, "fiveHour");
  assert.deepEqual(geminiWindows(usage([quota("gemini-pro", 20, { modelLabel: "Gemini Pro", windowMinutes: 300 })])), []);
  assert.deepEqual(geminiWindows(usage([quota("gemini-argon-weekly", 20, { modelLabel: "Gemini Models · Weekly", windowMinutes: 10080 })])), []);
  assert.deepEqual(geminiWindows(usage([quota("image", 20, { modelLabel: "Gemini Image", windowMinutes: 10080 })])), []);
  assert.deepEqual(geminiWindows(usage([quota("claude-session", 20, { windowMinutes: 300 })])), []);
});

test("Gemini cadence aliases preserve zero and unknown without inventing values", () => {
  const windows = geminiWindows(usage([
    quota("gemini/weekly", null, { modelLabel: "Gemini · Weekly" }),
    quota("gemini-5h", 0),
  ]));
  assert.equal(windows[0].quota.remainingPercent, 0);
  assert.equal(windows[1].quota.remainingPercent, null);
  const duplicate = geminiWindows(usage([
    quota("gemini-weekly", null), quota("gemini/weekly", 60), quota("gemini-weekly", 70),
  ]));
  assert.equal(duplicate.length, 1);
  assert.equal(duplicate[0].quota.remainingPercent, 60);
});

test("zero is a known exhausted quota and null never becomes zero or full", () => {
  assert.equal(geminiEnergy(usage([quota("Gemini", 0)])), 0);
  for (const value of [null, undefined, NaN, Infinity, -1, 101, "50"]) {
    assert.equal(knownQuotaPercent(value), null);
    assert.equal(geminiEnergy(usage([quota("gemini", value)])), null);
  }
  assert.equal(geminiEnergy(usage([quota("Claude", 50)])), null);
});

test("unavailable or disabled snapshots cannot supply stale pet energy", () => {
  for (const status of ["connecting", "unavailable", "disabled"]) {
    assert.equal(geminiEnergy(usage([quota("gemini", 99)], { status })), null);
  }
  assert.equal(geminiEnergy(null), null);
});

test("default cards contain only Gemini windows while full model details stay collapsed", () => {
  const html = render(usage([
    quota("gemini-weekly", 70, { modelLabel: "Gemini Models · Weekly Limit Remaining" }),
    quota("gemini-session", 49, { modelLabel: "Gemini Models · Five Hour Limit Remaining" }),
    quota("Claude Sonnet", 20),
  ], { accountLabel: "masked-account", planType: "Pro" }));
  const [main, details] = html.split('<details class="quota-disclosure">');
  assert.match(main, /5 Hour/);
  assert.match(main, /Weekly/);
  assert.match(main, /70% left/);
  assert.match(main, /49% left/);
  assert.doesNotMatch(main, /Claude Sonnet|masked-account|20% left|plan-badge/);
  assert.match(details, /Claude Sonnet/);
  assert.match(details, /20% left/);
  assert.match(details, /masked-account/);
  assert.match(details, /Gemini Models · Weekly Limit Remaining/);
  assert.doesNotMatch(html, /<details[^>]*\bopen/);
});

test("unknown model quota shows no invented percentage or progress bar", () => {
  const html = render(usage([quota("Gemini Pro", null, { resetDescription: "Refreshes tomorrow" })]));
  assert.match(html, /Remaining quota not reported/);
  assert.match(html, /Refreshes tomorrow/);
  assert.doesNotMatch(html, /0%|100%|class="progress"/);
});

test("disabled monitoring hides stale model quotas and account metadata", () => {
  const html = render(usage([quota("Gemini Pro", 77)], { accountLabel: "old-account" }), { antigravityEnabled: false });
  assert.match(html, /Enable Antigravity monitoring/);
  assert.doesNotMatch(html, /77%|old-account|Gemini Pro/);
});

test("connection failures display localized guidance without raw internal errors", () => {
  for (const errorCode of ["notRunning", "connectionFailed", "noQuota", "probeFailed", "unsupportedVersion"]) {
    const snapshot = usage([], { status: "unavailable", errorCode, error: "private/internal transport details" });
    const en = antigravityMessage(snapshot, "en");
    const zh = antigravityMessage(snapshot, "zh-CN");
    assert.ok(en.length > 15);
    assert.match(zh, /Antigravity/);
    assert.notEqual(en, zh);
    assert.doesNotMatch(render(snapshot), /private\/internal/);
  }
});

test("empty and connecting snapshots give honest waiting or no-quota states", () => {
  assert.match(render(null), /Waiting for Antigravity/);
  assert.match(render(usage()), /has not reported model quotas/);
  assert.doesNotMatch(render(usage()), /0%|100%/);
});
