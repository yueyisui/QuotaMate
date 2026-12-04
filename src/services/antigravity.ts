import type { AntigravityUsage, ModelQuota } from "../types";

export interface GeminiWindow {
  key: "fiveHour" | "weekly";
  shortLabel: "5h" | "W";
  quota: ModelQuota;
}

/** Null and invalid values stay unknown instead of implying full or empty quota. */
export function knownQuotaPercent(value: number | null | undefined): number | null {
  return typeof value === "number" && Number.isFinite(value) && value >= 0 && value <= 100
    ? value : null;
}

const normalized = (value: string) => value.toLowerCase().replace(/[_-]+/g, " ").replace(/\s+/g, " ").trim();

function cadence(value: string): GeminiWindow["key"] | null {
  const label = normalized(value);
  if (/^(?:5h|5 hours?|five hours?|session)(?:\s+(?:limit|quota|remaining))*$/.test(label)) return "fiveHour";
  if (/^(?:weekly|week|7d)(?:\s+(?:limit|quota|remaining))*$/.test(label)) return "weekly";
  return null;
}

/** Recognize the ordinary shared Gemini pool, not a model-specific allowance. */
function ordinaryGeminiWindow(quota: ModelQuota): GeminiWindow["key"] | null {
  if (/image|imagen|nano.?banana|autocomplete|embedding|audio|video|\bveo\b|\btts\b|speech/i.test(`${quota.modelId} ${quota.modelLabel}`)) return null;
  const parts = quota.modelId.toLowerCase().split("/");
  const bucket = normalized(parts[parts.length - 1] || "");
  const canonicalBody = bucket.replace(/^gemini(?: models?)?\s+/, "");
  const canonical = canonicalBody !== bucket ? cadence(canonicalBody) : null;
  // A named Gemini model must not become the shared pool just because a
  // generic group label or period was also present on the response row.
  if (bucket.startsWith("gemini ") && !canonical) return null;
  const genericGroup = parts.slice(0, -1).some((part) => /^(?:gemini|gemini models?)$/.test(normalized(part)));
  const label = quota.modelLabel.trim().replace(/^google\s+/i, "");
  const labelBody = label.replace(/^gemini(?:\s+models?)?\s*(?:[·:|/–-]\s*)?/i, "");
  const genericLabel = /^gemini(?:\s+models?)?\s*$/i.test(label)
    || (labelBody !== label && cadence(labelBody) !== null);
  if (!canonical && !(genericGroup && cadence(bucket)) && !genericLabel) return null;
  if (quota.windowMinutes === 300) return "fiveHour";
  if (quota.windowMinutes === 10080) return "weekly";
  return canonical || (genericGroup ? cadence(bucket) : null) || cadence(labelBody);
}

/** Return only reported ordinary Gemini 5h/week buckets in a stable order. */
export function geminiWindows(usage: AntigravityUsage | null | undefined): GeminiWindow[] {
  if (usage?.status !== "available") return [];
  const selected = new Map<GeminiWindow["key"], ModelQuota>();
  for (const quota of usage.quotas) {
    const key = ordinaryGeminiWindow(quota);
    if (!key) continue;
    const existing = selected.get(key);
    const remaining = knownQuotaPercent(quota.remainingPercent);
    const previous = existing && knownQuotaPercent(existing.remainingPercent);
    if (!existing || (remaining !== null && (previous === null || previous === undefined || remaining < previous))) {
      selected.set(key, quota);
    }
  }
  return (["fiveHour", "weekly"] as const).flatMap((key) => {
    const quota = selected.get(key);
    return quota ? [{ key, shortLabel: key === "fiveHour" ? "5h" as const : "W" as const, quota }] : [];
  });
}

/** Energy prefers ordinary Gemini buckets; legacy text models remain compatible. */
export function geminiQuota(usage: AntigravityUsage | null | undefined): ModelQuota | null {
  if (usage?.status !== "available") return null;
  const windows = geminiWindows(usage);
  const candidates = windows.length ? windows.map((window) => window.quota) : usage.quotas.filter((quota) =>
    /gemini/i.test(`${quota.modelId} ${quota.modelLabel}`)
    && !/image|imagen|nano.?banana|autocomplete|embedding|\blite\b|audio|video|\bveo\b|\btts\b|speech/i.test(`${quota.modelId} ${quota.modelLabel}`)
    && !/(?:weekly|session|5h|five.hour)/i.test(quota.modelId));
  let selected: ModelQuota | null = null;
  for (const quota of candidates) {
    const value = knownQuotaPercent(quota.remainingPercent);
    if (value !== null && (selected === null || value < selected.remainingPercent!)) selected = quota;
  }
  return selected;
}

export function geminiEnergy(usage: AntigravityUsage | null | undefined): number | null {
  return geminiQuota(usage)?.remainingPercent ?? null;
}
