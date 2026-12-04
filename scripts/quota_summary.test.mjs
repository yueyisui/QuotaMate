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
const geminiUrl = dataUrl(compile("../src/services/antigravity.ts"));
const codexUrl = dataUrl(compile("../src/services/quota.ts"));
const componentUrl = dataUrl(compile("../src/components/QuotaSummary.tsx")
  .replaceAll('"../i18n"', JSON.stringify(i18nUrl))
  .replaceAll('"../services/antigravity"', JSON.stringify(geminiUrl))
  .replaceAll('"../services/quota"', JSON.stringify(codexUrl))
  .replaceAll('"react/jsx-runtime"', JSON.stringify(jsxRuntime)));
const { QuotaSummary } = await import(componentUrl);

const window = (windowMinutes, remainingPercent) => ({
  windowMinutes, remainingPercent, usedPercent: remainingPercent === null ? null : 100 - remainingPercent,
  resetAt: 1796270400,
});
const codex = (change = {}) => ({
  fiveHour: window(300, 82), weekly: window(10080, 68), otherWindows: [],
  planType: "Private Codex plan", accountLabel: "c***@example.test",
  rateLimitResetCredits: null, lastUpdated: 1796270000, status: "available", error: null,
  ...change,
});
const quota = (modelId, remainingPercent, change = {}) => ({
  modelId, modelLabel: modelId, remainingPercent, resetAt: 1796270400,
  resetDescription: "Private reset prose", ...change,
});
const gemini = (change = {}) => ({
  quotas: [
    quota("group-0/gemini-weekly", 28, { modelLabel: "Gemini Models · Weekly Limit Remaining", windowMinutes: 10080 }),
    quota("group-0/gemini-session", 49, { modelLabel: "Gemini Models · Five Hour Limit Remaining", windowMinutes: 300 }),
    quota("group-1/claude-weekly", 15, { modelLabel: "Claude and GPT models · Weekly Limit Remaining" }),
  ],
  accountLabel: "g***@example.test", planType: "Private Gemini plan", lastUpdated: 1796270000,
  status: "available", errorCode: null, error: null, ...change,
});
const config = {
  language: "en", antigravityEnabled: true, compactShowAntigravity: true,
  compactShowFiveHour: true, compactShowWeekly: true,
};
const render = ({ usage = codex(), antigravityUsage = gemini(), settings = {}, compact = false } = {}) =>
  renderToStaticMarkup(createElement(QuotaSummary, {
    usage, antigravityUsage, config: { ...config, ...settings }, compact,
  }));
const metrics = (html, source) => Array.from(
  html.matchAll(new RegExp(`aria-label="${source} (5h|W) ([^"]*)"`, "g")),
  (match) => [match[1], match[2]],
);
const hasSource = (html, source) => html.includes(`class="quota-summary__row quota-summary__row--${source.toLowerCase()}"`);

test("weekly-only Codex keeps no extra 5h while Gemini shows its two windows", () => {
  const html = render({ usage: codex({ fiveHour: null, planType: "100 dollar member" }), compact: true });
  assert.deepEqual(metrics(html, "Codex"), [["W", "68%"]]);
  assert.deepEqual(metrics(html, "Gemini"), [["5h", "49%"], ["W", "28%"]]);
});

test("both sources show 5h and weekly without unrelated durations", () => {
  const html = render({ usage: codex({ otherWindows: [window(60, 11)] }) });
  assert.deepEqual(metrics(html, "Codex"), [["5h", "82%"], ["W", "68%"]]);
  assert.deepEqual(metrics(html, "Gemini"), [["5h", "49%"], ["W", "28%"]]);
  assert.doesNotMatch(html, /1h|11%/);
});

test("unknown values render dashes while actual zero stays 0 percent", () => {
  const html = render({
    usage: codex({ fiveHour: window(300, null), weekly: window(10080, 0) }),
    antigravityUsage: gemini({ quotas: [quota("gemini-session", null), quota("gemini-weekly", 0)] }),
  });
  assert.deepEqual(metrics(html, "Codex"), [["5h", "Unavailable"], ["W", "0%"]]);
  assert.deepEqual(metrics(html, "Gemini"), [["5h", "Unavailable"], ["W", "0%"]]);
  assert.equal((html.match(/<strong>—<\/strong>/g) || []).length, 2);
  assert.equal((html.match(/<strong>0<span>%<\/span><\/strong>/g) || []).length, 2);
  assert.doesNotMatch(html, /100%/);
});

test("the readout contains no raw model names, plans, accounts or other families", () => {
  const html = render();
  assert.ok(hasSource(html, "Codex"));
  assert.ok(hasSource(html, "Gemini"));
  assert.match(html, /quota-summary__source[^>]*title="Codex">C<\/span>/);
  assert.match(html, /quota-summary__source[^>]*title="Gemini">G<\/span>/);
  assert.doesNotMatch(html, /Gemini Models|Weekly Limit Remaining|Five Hour Limit Remaining|Claude|GPT|Private|example\.test|179627/);
});

test("compact window preferences apply to both Codex and Gemini", () => {
  const weekly = render({ compact: true, settings: { compactShowFiveHour: false, compactShowWeekly: true } });
  assert.deepEqual(metrics(weekly, "Codex"), [["W", "68%"]]);
  assert.deepEqual(metrics(weekly, "Gemini"), [["W", "28%"]]);
  const fiveHour = render({ compact: true, settings: { compactShowFiveHour: true, compactShowWeekly: false } });
  assert.deepEqual(metrics(fiveHour, "Codex"), [["5h", "82%"]]);
  assert.deepEqual(metrics(fiveHour, "Gemini"), [["5h", "49%"]]);
});

test("compact fallback uses each provider's reported windows independently", () => {
  const fiveHour = render({
    compact: true, settings: { compactShowFiveHour: true, compactShowWeekly: false },
    usage: codex({ fiveHour: null, otherWindows: [window(60, 11)] }),
  });
  assert.deepEqual(metrics(fiveHour, "Codex"), [["W", "68%"]]);
  assert.deepEqual(metrics(fiveHour, "Gemini"), [["5h", "49%"]]);

  const weekly = render({
    compact: true, settings: { compactShowFiveHour: false, compactShowWeekly: true },
    antigravityUsage: gemini({ quotas: [quota("gemini-session", 0)] }),
  });
  assert.deepEqual(metrics(weekly, "Codex"), [["W", "68%"]]);
  assert.deepEqual(metrics(weekly, "Gemini"), [["5h", "0%"]]);
});

test("a reported unknown percentage retains the selected window", () => {
  const html = render({
    compact: true, settings: { compactShowFiveHour: true, compactShowWeekly: false },
    usage: codex({ fiveHour: window(300, null) }),
    antigravityUsage: gemini({ quotas: [quota("gemini-session", null), quota("gemini-weekly", 50)] }),
  });
  assert.deepEqual(metrics(html, "Codex"), [["5h", "Unavailable"]]);
  assert.deepEqual(metrics(html, "Gemini"), [["5h", "Unavailable"]]);
});

test("pet readout ignores compact-only window and Gemini visibility preferences", () => {
  const html = render({ settings: { compactShowFiveHour: false, compactShowWeekly: false, compactShowCodex: false, compactShowAntigravity: false } });
  assert.deepEqual(metrics(html, "Codex"), [["5h", "82%"], ["W", "68%"]]);
  assert.deepEqual(metrics(html, "Gemini"), [["5h", "49%"], ["W", "28%"]]);
});

test("connecting and unavailable sources cannot reveal old percentages", () => {
  for (const status of ["connecting", "unavailable"]) {
    const html = render({ usage: codex({ status }), antigravityUsage: gemini({ status }) });
    assert.deepEqual(metrics(html, "Codex"), []);
    assert.deepEqual(metrics(html, "Gemini"), []);
    assert.equal((html.match(/class="quota-summary__empty"/g) || []).length, 2);
    assert.doesNotMatch(html, /82|68|49|28|15%/);
  }
});

test("one unavailable source does not erase the other source's real windows", () => {
  const codexOffline = render({ usage: codex({ status: "unavailable" }) });
  assert.deepEqual(metrics(codexOffline, "Codex"), []);
  assert.deepEqual(metrics(codexOffline, "Gemini"), [["5h", "49%"], ["W", "28%"]]);
  const geminiOffline = render({ antigravityUsage: gemini({ status: "unavailable" }) });
  assert.deepEqual(metrics(geminiOffline, "Codex"), [["5h", "82%"], ["W", "68%"]]);
  assert.deepEqual(metrics(geminiOffline, "Gemini"), []);
});

test("disabling Antigravity monitoring leaves only Codex in both displays", () => {
  for (const compact of [false, true]) {
    const html = render({ compact, settings: { antigravityEnabled: false } });
    assert.ok(hasSource(html, "Codex"));
    assert.ok(!hasSource(html, "Gemini"));
    assert.deepEqual(metrics(html, "Codex"), [["5h", "82%"], ["W", "68%"]]);
    assert.doesNotMatch(html, /Gemini|49|28/);
  }
});

test("compact Gemini visibility does not fabricate a hidden provider row", () => {
  const html = render({ compact: true, settings: { compactShowAntigravity: false } });
  assert.ok(!hasSource(html, "Gemini"));
  assert.deepEqual(metrics(html, "Codex"), [["5h", "82%"], ["W", "68%"]]);
});

test("compact Gemini remains visible when Codex is hidden", () => {
  const html = render({ compact: true, settings: { compactShowCodex: false } });
  assert.ok(!hasSource(html, "Codex"));
  assert.ok(hasSource(html, "Gemini"));
  assert.deepEqual(metrics(html, "Gemini"), [["5h", "49%"], ["W", "28%"]]);
  assert.doesNotMatch(html, /quota-summary--dual/);
});

test("compact display keeps the QuotaMate logo when both sources are hidden", () => {
  const html = render({ compact: true, settings: { compactShowCodex: false, compactShowAntigravity: false } });
  assert.ok(!hasSource(html, "Codex"));
  assert.ok(!hasSource(html, "Gemini"));
  assert.match(html, /aria-label="QuotaMate"/);
});

test("legacy model percentages without a known period stay in details only", () => {
  const html = render({ antigravityUsage: gemini({ quotas: [quota("gemini-pro", 41)] }) });
  assert.ok(hasSource(html, "Gemini"));
  assert.deepEqual(metrics(html, "Gemini"), []);
  assert.doesNotMatch(html, /41%|gemini-pro/);
});
