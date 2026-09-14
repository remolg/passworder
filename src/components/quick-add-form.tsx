import { ArrowLeft, LockKeyhole, Star } from "lucide-react";

import { EntryFormFields } from "@/components/entry-form-fields";
import { Button } from "@/components/ui/button";
import { useI18n } from "@/lib/i18n";
import { cn } from "@/lib/utils";
import { EntryFormValues, ShortcutFormField, VaultFolder } from "@/types/vault";

interface QuickAddFormProps {
  values: EntryFormValues;
  folders: VaultFolder[];
  busy: boolean;
  onBack: () => void;
  onChange: <K extends keyof EntryFormValues>(
    field: K,
    value: EntryFormValues[K],
  ) => void;
  onCopyPassword?: (value: string) => Promise<boolean>;
  onOpenUrl?: (url: string) => void;
  isShortcutAvailable?: (shortcut: string, field: ShortcutFormField) => boolean;
  onShortcutRejected?: (messageKey: string) => void;
  onShortcutSuspendChange?: (suspended: boolean) => void;
  onSubmit: () => void;
  onGeneratePassword: () => void;
}

export function QuickAddForm({
  values,
  folders,
  busy,
  onBack,
  onChange,
  onCopyPassword,
  onOpenUrl,
  isShortcutAvailable,
  onShortcutRejected,
  onShortcutSuspendChange,
  onSubmit,
  onGeneratePassword,
}: QuickAddFormProps) {
  const { language, t } = useI18n();
  const compactTitle = language === "tr" ? "Yeni kayıt" : "New entry";

  return (
    <section className="flex h-full min-h-0 flex-col overflow-hidden">
      <div className="min-h-0 flex-1 overflow-y-auto px-5 pb-5 pt-4">
        <div className="mb-4 border-b border-white/[0.05] pb-4">
          <div className="flex items-center justify-between gap-3">
            <div className="flex min-w-0 items-center gap-2">
              <button
                type="button"
                onClick={onBack}
                className="flex h-8 w-8 shrink-0 items-center justify-center rounded-[10px] text-muted-foreground transition-colors hover:bg-white/[0.04] hover:text-foreground"
                aria-label={t("quickAdd.back")}
                title={t("quickAdd.back")}
              >
                <ArrowLeft className="h-4 w-4" />
              </button>
              <h2 className="truncate text-[14px] font-semibold text-foreground">
                {compactTitle}
              </h2>
            </div>
            <button
              type="button"
              onClick={() => onChange("favorite", !values.favorite)}
              className={cn(
                "flex h-8 w-8 shrink-0 items-center justify-center transition-colors",
                values.favorite
                  ? "text-primary"
                  : "text-muted-foreground hover:text-foreground",
              )}
              aria-label={
                values.favorite ? t("passwords.unfavorite") : t("passwords.favorite")
              }
              title={
                values.favorite ? t("passwords.unfavorite") : t("passwords.favorite")
              }
            >
              <Star className={cn("h-4 w-4", values.favorite && "fill-current")} />
            </button>
          </div>
        </div>

        <EntryFormFields
          values={values}
          folders={folders}
          onChange={onChange}
          onCopyPassword={onCopyPassword}
          onOpenUrl={onOpenUrl}
          isShortcutAvailable={isShortcutAvailable}
          onShortcutRejected={onShortcutRejected}
          onShortcutSuspendChange={onShortcutSuspendChange}
          onGeneratePassword={onGeneratePassword}
        />
      </div>

      <div className="shrink-0 border-t border-white/[0.05] px-4 py-3">
        <Button
          type="button"
          className="h-9 w-full px-2 text-[12px]"
          onClick={onSubmit}
          disabled={busy}
        >
          <LockKeyhole className="h-3.5 w-3.5 shrink-0" />
          <span className="truncate">{t("quickAdd.save")}</span>
        </Button>
      </div>
    </section>
  );
}
