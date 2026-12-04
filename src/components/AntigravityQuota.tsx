import type { AntigravityUsage, AppConfig, ModelQuota } from "../types";
import { translator, type LanguagePreference } from "../i18n";
import { geminiWindows, knownQuotaPercent } from "../services/antigravity";
import { formatCountdown, formatResetTime } from "./UsageCard";

export function antigravityMessage(usage: AntigravityUsage | null, language?: LanguagePreference) {
  const t = translator(language);
  if (!usage || usage.status === "connecting") return t("antigravityWaiting");
  if (usage.status === "disabled") return t("antigravityDisabledDesc");
  const messages = {
    notRunning: "antigravityNotRunning", connectionFailed: "antigravityConnectionFailed",
    noQuota: "antigravityNoQuota", probeFailed: "antigravityProbeFailed",
    unsupportedVersion: "antigravityUnsupported",
  } as const;
  const key = messages[usage.errorCode as keyof typeof messages];
  return key ? t(key) : t(usage.status === "available" ? "antigravityNoQuota" : "antigravityConnectionFailed");
}

function ModelQuotaCard({ quota, config, title }: { quota: ModelQuota; config: AppConfig; title?: string }) {
  const t = translator(config.language);
  const remaining = knownQuotaPercent(quota.remainingPercent);
  const rawLabel = quota.modelLabel || quota.modelId;
  const label = title || rawLabel;
  return <section className="usage-card model-quota-card">
    <div className="usage-card__heading">
      <span title={rawLabel}>{label}</span>
      <strong>{remaining === null ? t("quotaPercentUnknown") : `${Math.round(remaining)}% ${t("remaining")}`}</strong>
    </div>
    {remaining !== null ? <div className="progress" aria-label={`${label} ${Math.round(remaining)}% ${t("remaining")}`}>
      <span style={{ width: `${remaining}%` }} />
    </div> : <p className="muted model-quota-unknown">{t("antigravityPercentUnknown")}</p>}
    {config.showResetCountdown && <div className="usage-card__meta">
      <span>{quota.resetAt ? formatCountdown(quota.resetAt, config.language) : quota.resetDescription || t("resetUnavailable")}</span>
      {quota.resetAt && <span>{formatResetTime(quota.resetAt, config.language)}</span>}
    </div>}
  </section>;
}

export function AntigravityQuota({ usage, config, compact = false }: {
  usage: AntigravityUsage | null; config: AppConfig; compact?: boolean;
}) {
  const t = translator(config.language);
  const enabled = config.antigravityEnabled;
  const effective = enabled ? usage : { ...usage, status: "disabled" } as AntigravityUsage;
  const available = enabled && usage?.status === "available";
  const quotas = available ? usage.quotas : [];
  const windows = available ? geminiWindows(usage) : [];
  const updated = usage?.lastUpdated
    ? new Date(usage.lastUpdated * 1000).toLocaleTimeString(config.language === "system" ? undefined : config.language)
    : "—";
  return <section className={`provider-section provider-section--antigravity ${compact ? "provider-section--compact" : ""}`}>
    <div className="provider-heading">
      <div><span className="provider-mark provider-mark--gemini">G</span><h2>{t("geminiUsage")}</h2></div>
    </div>
    {!available || !quotas.length ? <p className="quota-note" role="status">{antigravityMessage(effective, config.language)}</p>
      : windows.length ? <div className="usage-stack">{windows.map(({ key, quota }) => <ModelQuotaCard key={key} quota={quota} config={config} title={t(key === "fiveHour" ? "fiveHour" : "weekly")} />)}</div>
        : <p className="quota-note" role="status">{t("geminiWindowsMissing")}</p>}
    {enabled && <details className="quota-disclosure">
      <summary>{t("quotaDetails")}</summary>
      <div className="quota-disclosure__content">
        <div className={compact ? "compact-facts provider-facts" : "facts-grid provider-facts"}>
          <div><span>{t("antigravityAccount")}</span><strong>{usage?.accountLabel || t("antigravityAccountUnknown")}</strong></div>
          <div><span>{t("antigravityPlan")}</span><strong>{usage?.planType || t("planUnavailable")}</strong></div>
          <div><span>{t("lastUpdated")}</span><strong>{updated}</strong></div>
        </div>
        {quotas.length > 0 && <>
          <h3 className="quota-disclosure__heading">{t("reportedModels")}</h3>
          <div className="usage-stack">{quotas.map((quota, index) => <ModelQuotaCard key={`${quota.modelId}-${index}`} quota={quota} config={config} />)}</div>
        </>}
      </div>
    </details>}
  </section>;
}
