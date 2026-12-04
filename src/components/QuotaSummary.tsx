import type { AntigravityUsage, AppConfig, CodexUsage } from "../types";
import { translator } from "../i18n";
import { geminiWindows, knownQuotaPercent } from "../services/antigravity";
import { quotaShortLabel, quotaWindows } from "../services/quota";

type Metric = { label: string; remaining: number | null };

function SummaryRow({ source, metrics, waiting }: { source: "Codex" | "Gemini"; metrics: Metric[]; waiting: string }) {
  return <div className={`quota-summary__row quota-summary__row--${source.toLowerCase()}`} aria-label={source}>
    <span className="quota-summary__source" title={source}>{source === "Codex" ? "C" : "G"}</span>
    <div className="quota-summary__values">
      {metrics.length ? metrics.map(({ label, remaining }) => <span className="quota-summary__metric" key={label}
        aria-label={`${source} ${label} ${remaining === null ? waiting : `${Math.round(remaining)}%`}`}>
        <small>{label}</small><strong>{remaining === null ? "—" : <>{Math.round(remaining)}<span>%</span></>}</strong>
      </span>) : <span className="quota-summary__empty" title={waiting}>—</span>}
    </div>
  </div>;
}

/** A quiet, shared readout for both floating modes. Details stay one click away. */
export function QuotaSummary({ usage, antigravityUsage, config, compact = false }: {
  usage: CodexUsage; antigravityUsage: AntigravityUsage | null; config: AppConfig; compact?: boolean;
}) {
  const t = translator(config.language);
  const codex = usage.status === "available" ? quotaWindows(usage,
    compact ? config.compactShowFiveHour : true, compact ? config.compactShowWeekly : true)
    .filter((window) => window.windowMinutes === 300 || window.windowMinutes === 10080) : [];
  const showGemini = config.antigravityEnabled && (!compact || config.compactShowAntigravity);
  const gemini = showGemini ? geminiWindows(antigravityUsage) : [];
  return <div className={`quota-summary ${showGemini ? "quota-summary--dual" : ""}`}>
    <SummaryRow source="Codex" metrics={codex.map((window) => ({ label: quotaShortLabel(window), remaining: knownQuotaPercent(window.remainingPercent) }))}
      waiting={t(usage.status === "connecting" ? "quotaWaiting" : "quotaUnavailable")} />
    {showGemini && <SummaryRow source="Gemini" metrics={gemini.map(({ shortLabel, quota }) => ({ label: shortLabel, remaining: knownQuotaPercent(quota.remainingPercent) }))}
      waiting={t(!antigravityUsage || antigravityUsage.status === "connecting" ? "quotaWaiting" : "quotaUnavailable")} />}
  </div>;
}
