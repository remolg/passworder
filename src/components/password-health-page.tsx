import { AlertTriangle, Copy, ShieldAlert } from "lucide-react";

import { ServiceLogoBadge } from "@/components/service-logo-badge";
import { useI18n } from "@/lib/i18n";
import { analyzePasswordHealth } from "@/lib/password-health";
import { VaultEntry } from "@/types/vault";

interface PasswordHealthPageProps {
  entries: VaultEntry[];
  onOpenEntry: (entry: VaultEntry) => void;
}

export function PasswordHealthPage({ entries, onOpenEntry }: PasswordHealthPageProps) {
  const { language, t } = useI18n();
  const compactTitle = language === "tr" ? "Denetim" : "Health";
  const report = analyzePasswordHealth(entries);
  const issueCount = report.weakEntries.length + report.reusedGroups.length;

  return (
    <section className="flex h-full flex-col overflow-hidden">
      <div className="px-5 pt-4">
        <h2 className="text-[14px] font-semibold text-foreground">{compactTitle}</h2>
        <p className="mt-1 text-[11px] text-muted-foreground">
          {issueCount === 0 ? t("health.allClear") : t("health.summary", { count: issueCount })}
        </p>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto px-5 pb-5 pt-4">
        {issueCount === 0 ? (
          <div className="flex h-full flex-col items-center justify-center text-center">
            <ShieldAlert className="h-8 w-8 text-primary" />
            <p className="mt-4 text-[14px] font-medium text-foreground">{t("health.emptyTitle")}</p>
            <p className="mt-2 max-w-[220px] text-[12px] leading-6 text-muted-foreground">
              {t("health.emptyDescription")}
            </p>
          </div>
        ) : (
          <div className="space-y-5">
            {report.reusedGroups.length > 0 ? (
              <section>
                <div className="mb-2 flex items-center gap-2 text-primary">
                  <Copy className="h-4 w-4" />
                  <h3 className="text-[12px] font-semibold">{t("health.reusedTitle")}</h3>
                </div>
                <div className="space-y-2">
                  {report.reusedGroups.map((group) => (
                    <div
                      key={group.entries.map((entry) => entry.id).join("-")}
                      className="rounded-[14px] border border-white/[0.06] bg-white/[0.02] p-3"
                    >
                      <p className="text-[11px] text-muted-foreground">
                        {t("health.reusedCount", { count: group.entries.length })}
                      </p>
                      <div className="mt-2 space-y-1">
                        {group.entries.map((entry) => (
                          <HealthEntryButton
                            key={entry.id}
                            entry={entry}
                            onOpenEntry={onOpenEntry}
                          />
                        ))}
                      </div>
                    </div>
                  ))}
                </div>
              </section>
            ) : null}

            {report.weakEntries.length > 0 ? (
              <section>
                <div className="mb-2 flex items-center gap-2 text-primary">
                  <AlertTriangle className="h-4 w-4" />
                  <h3 className="text-[12px] font-semibold">{t("health.weakTitle")}</h3>
                </div>
                <div className="space-y-1">
                  {report.weakEntries.map((entry) => (
                    <HealthEntryButton key={entry.id} entry={entry} onOpenEntry={onOpenEntry} />
                  ))}
                </div>
              </section>
            ) : null}
          </div>
        )}
      </div>
    </section>
  );
}

function HealthEntryButton({
  entry,
  onOpenEntry,
}: {
  entry: VaultEntry;
  onOpenEntry: (entry: VaultEntry) => void;
}) {
  return (
    <button
      type="button"
      onClick={() => onOpenEntry(entry)}
      className="flex w-full items-center gap-2.5 rounded-[12px] px-2 py-2 text-left transition-colors hover:bg-white/[0.04]"
    >
      <span className="flex h-8 w-8 shrink-0 overflow-hidden rounded-[10px]">
        <ServiceLogoBadge
          service={entry.service}
          logoId={entry.logoId}
          customLogoDataUrl={entry.customLogoDataUrl}
          imageClassName="h-5 w-5"
          fallbackClassName="text-[14px]"
        />
      </span>
      <span className="min-w-0">
        <span className="block truncate text-[13px] font-medium text-foreground">
          {entry.service}
        </span>
        <span className="block truncate text-[11px] text-muted-foreground">
          {entry.username || "—"}
        </span>
      </span>
    </button>
  );
}
