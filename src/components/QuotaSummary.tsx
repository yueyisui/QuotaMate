import type { AntigravityUsage, AppConfig, CodexUsage } from "../types";
import { translator } from "../i18n";
import { geminiWindows, knownQuotaPercent } from "../services/antigravity";
import { quotaShortLabel, quotaWindows } from "../services/quota";

type Metric = { label: string; remaining: number | null };

function selectMetrics(metrics: Metric[], showFiveHour: boolean, showWeekly: boolean): Metric[] {
  if (!showFiveHour && !showWeekly) return [];
  const selected = metrics.filter(({ label }) => label === "5h" ? showFiveHour : showWeekly);
  return selected.length ? selected : metrics;
}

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
  const showFiveHour = !compact || config.compactShowFiveHour;
  const showWeekly = !compact || config.compactShowWeekly;
  const showCodex = !compact || config.compactShowCodex !== false;
  const codex = showCodex && usage.status === "available" ? quotaWindows(usage)
    .filter((window) => window.windowMinutes === 300 || window.windowMinutes === 10080)
    .map((window) => ({ label: quotaShortLabel(window), remaining: knownQuotaPercent(window.remainingPercent) })) : [];
  const showGemini = config.antigravityEnabled && (!compact || config.compactShowAntigravity);
  const gemini = showGemini ? geminiWindows(antigravityUsage)
    .map(({ shortLabel, quota }) => ({ label: shortLabel, remaining: knownQuotaPercent(quota.remainingPercent) })) : [];
  if (!showCodex && !showGemini) return <span className="compact-logo" aria-label="QuotaMate">Q</span>;
  return <div className={`quota-summary ${showCodex && showGemini ? "quota-summary--dual" : ""}`}>
    {showCodex && <SummaryRow source="Codex" metrics={selectMetrics(codex, showFiveHour, showWeekly)}
      waiting={t(usage.status === "connecting" ? "quotaWaiting" : "quotaUnavailable")} />}
    {showGemini && <SummaryRow source="Gemini" metrics={selectMetrics(gemini, showFiveHour, showWeekly)}
      waiting={t(!antigravityUsage || antigravityUsage.status === "connecting" ? "quotaWaiting" : "quotaUnavailable")} />}
  </div>;
}
