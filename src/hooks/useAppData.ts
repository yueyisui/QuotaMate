import { useCallback, useEffect, useRef, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { backend } from "../services/backend";
import { resolvedLanguage } from "../i18n";
import { createConfigSaveQueue } from "../services/configSaveQueue";
import type { AntigravityUsage, AppConfig, CodexUsage, RuntimeStatus } from "../types";

export function useAppData({ queueConfigSaves = false }: { queueConfigSaves?: boolean } = {}) {
  const [usage, setUsage] = useState<CodexUsage | null>(null);
  const [antigravityUsage, setAntigravityUsage] = useState<AntigravityUsage | null>(null);
  const [config, setConfig] = useState<AppConfig | null>(null);
  const [runtime, setRuntime] = useState<RuntimeStatus | null>(null);
  const [appVersion, setAppVersion] = useState("");
  const [error, setError] = useState<string | null>(null);
  const configSaves = useRef<ReturnType<typeof createConfigSaveQueue<AppConfig>> | null>(null);
  if ((__QUOTAMATE_PLATFORM__ === "linux" || queueConfigSaves) && !configSaves.current) {
    configSaves.current = createConfigSaveQueue(
      backend.getConfig, backend.saveConfig, setConfig,
      (reason) => setError(reason === null ? null : String(reason)),
    );
  }

  const receiveConfig = useCallback((next: AppConfig) => {
    if (configSaves.current) configSaves.current.receive(next);
    else setConfig(next);
  }, []);

  useEffect(() => {
    document.documentElement.lang = resolvedLanguage(config?.language);
  }, [config?.language]);

  useEffect(() => {
    let mounted = true;
    const revisions = { usage: 0, antigravity: 0, config: 0, runtime: 0 };
    const unlisteners = [
      listen<CodexUsage>("usage-updated", ({ payload }) => {
        if (mounted) { revisions.usage++; setUsage(payload); }
      }),
      listen<AntigravityUsage>("antigravity-usage-updated", ({ payload }) => {
        if (mounted) { revisions.antigravity++; setAntigravityUsage(payload); }
      }),
      listen<AppConfig>("config-updated", ({ payload }) => {
        if (mounted) { revisions.config++; receiveConfig(payload); }
      }),
      listen<RuntimeStatus>("runtime-status-updated", ({ payload }) => {
        if (mounted) { revisions.runtime++; setRuntime(payload); }
      }),
    ];

    // Subscribe before requesting snapshots, and never let a delayed initial
    // response overwrite a newer push notification from either provider.
    void Promise.allSettled(unlisteners).then(() => {
      if (!mounted) return;
      const initial = { ...revisions };
      void Promise.all([
        backend.getUsage(), backend.getConfig(),
        backend.getRuntimeStatus(), backend.getAppVersion(),
      ]).then(([nextUsage, nextConfig, nextRuntime, version]) => {
        if (!mounted) return;
        if (revisions.usage === initial.usage) setUsage(nextUsage);
        if (revisions.config === initial.config) receiveConfig(nextConfig);
        if (revisions.runtime === initial.runtime) setRuntime(nextRuntime);
        setAppVersion(version);
      }).catch((reason) => { if (mounted) setError(String(reason)); });

      // Antigravity initialization remains independent of Codex.
      void backend.getAntigravityUsage().then((next) => {
        if (mounted && revisions.antigravity === initial.antigravity) setAntigravityUsage(next);
      }).catch(() => {
        if (mounted && revisions.antigravity === initial.antigravity) setAntigravityUsage({
          quotas: [], accountLabel: null, planType: null, lastUpdated: null,
          status: "unavailable", errorCode: "connectionFailed", error: null,
        });
      });
    });
    return () => {
      mounted = false;
      void Promise.allSettled(unlisteners).then((items) => items.forEach((item) => {
        if (item.status === "fulfilled") item.value();
      }));
    };
  }, [receiveConfig]);

  const saveConfig = useCallback(async (next: AppConfig) => {
    if (configSaves.current) return configSaves.current.patch(next);
    setConfig(next);
    try {
      const saved = await backend.saveConfig(next);
      setConfig(saved);
      setError(null);
      return saved;
    } catch (reason) {
      setError(String(reason));
      const restored = await backend.getConfig();
      setConfig(restored);
      throw reason;
    }
  }, []);

  const patchConfig = useCallback((change: Partial<AppConfig>) => {
    if (!configSaves.current) throw new Error("The configuration save queue is not enabled");
    return configSaves.current.patch(change);
  }, []);

  const refresh = useCallback(async () => {
    try {
      setError(null);
      await backend.refreshUsage();
    } catch (reason) {
      setError(String(reason));
    }
  }, []);

  return { usage, antigravityUsage, config, runtime, appVersion, error, setError, setConfig: receiveConfig, saveConfig, patchConfig, refresh };
}
