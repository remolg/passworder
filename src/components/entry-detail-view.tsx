import { useEffect, useState } from "react";
import { ArrowLeft, LockKeyhole, Star, Trash2 } from "lucide-react";

import { EntryFormFields } from "@/components/entry-form-fields";
import { Button } from "@/components/ui/button";
import { useI18n } from "@/lib/i18n";
import { cn } from "@/lib/utils";
import {
  EntryFormValues,
  ShortcutFormField,
  VaultEntry,
  VaultFolder,
} from "@/types/vault";

interface EntryDetailViewProps {
  entry: VaultEntry;
  folders: VaultFolder[];
  busy: boolean;
  onBack: () => void;
  onCopyPassword?: (value: string) => Promise<boolean>;
  onOpenUrl?: (url: string) => void;
  isShortcutAvailable?: (shortcut: string, field: ShortcutFormField) => boolean;
  onShortcutRejected?: (messageKey: string) => void;
  onShortcutSuspendChange?: (suspended: boolean) => void;
  onDelete: (entry: VaultEntry) => Promise<void> | void;
  onSave: (values: EntryFormValues) => Promise<void> | void;
  onToggleFavorite?: (favorite: boolean) => void;
}

export function EntryDetailView({
  entry,
  folders,
  busy,
  onBack,
  onCopyPassword,
  onOpenUrl,
  isShortcutAvailable,
  onShortcutRejected,
  onShortcutSuspendChange,
  onDelete,
  onSave,
  onToggleFavorite,
}: EntryDetailViewProps) {
  const { t } = useI18n();
  const [values, setValues] = useState<EntryFormValues>(() => toFormValues(entry));

  useEffect(() => {
    setValues(toFormValues(entry));
  }, [entry.id]);

  useEffect(() => {
    setValues((current) => {
      const nextFavorite = Boolean(entry.favorite);
      return current.favorite === nextFavorite
        ? current
        : { ...current, favorite: nextFavorite };
    });
  }, [entry.favorite]);

  return (
    <section className="flex h-full min-h-0 flex-col overflow-hidden">
      <div className="min-h-0 flex-1 overflow-y-auto px-5 pb-4 pt-4">
        <div className="mb-4 border-b border-white/[0.05] pb-4">
          <div className="flex items-start justify-between gap-3">
            <button
              type="button"
              onClick={onBack}
              className="flex h-8 w-8 shrink-0 items-center justify-center rounded-[10px] text-muted-foreground transition-colors hover:bg-white/[0.04] hover:text-foreground"
              aria-label={t("quickAdd.back")}
            >
              <ArrowLeft className="h-4 w-4" />
            </button>

            <div className="min-w-0 flex-1 text-right">
              <h2 className="text-[14px] font-semibold text-foreground">
                {t("edit.title")}
              </h2>
              <p className="mt-1 truncate text-[11px] text-muted-foreground">
                {entry.service}
              </p>
            </div>

            <button
              type="button"
              onClick={() => {
                const nextFavorite = !values.favorite;
                setValues((current) => ({
                  ...current,
                  favorite: nextFavorite,
                }));
                onToggleFavorite?.(nextFavorite);
              }}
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
          passwordHistory={entry.passwordHistory}
          onChange={(field, value) =>
            setValues((current) => ({
              ...current,
              [field]: value,
            }))
          }
          onCopyPassword={onCopyPassword}
          onOpenUrl={onOpenUrl}
          isShortcutAvailable={isShortcutAvailable}
          onShortcutRejected={onShortcutRejected}
          onShortcutSuspendChange={onShortcutSuspendChange}
        />
      </div>

      <div className="shrink-0 border-t border-white/[0.05] px-4 py-3">
        <div className="flex gap-2">
          <Button
            type="button"
            variant="destructive"
            className="h-9 min-w-0 flex-1 px-2 text-[12px]"
            onClick={() => void onDelete(entry)}
            disabled={busy}
          >
            <Trash2 className="h-3.5 w-3.5 shrink-0" />
            <span className="truncate">{t("passwords.deleteEntry")}</span>
          </Button>

          <Button
            type="button"
            className="h-9 min-w-0 flex-1 px-2 text-[12px]"
            onClick={() => void onSave(values)}
            disabled={busy}
          >
            <LockKeyhole className="h-3.5 w-3.5 shrink-0" />
            <span className="truncate">{t("edit.save")}</span>
          </Button>
        </div>
      </div>
    </section>
  );
}

function toFormValues(entry: VaultEntry): EntryFormValues {
  return {
    id: entry.id,
    service: entry.service,
    logoId: entry.logoId ?? "",
    folderId: entry.folderId ?? "",
    username: entry.username,
    usernameShortcut: entry.usernameShortcut,
    password: entry.password,
    passwordShortcut: entry.passwordShortcut,
    totpSecret: entry.totpSecret,
    totpShortcut: entry.totpShortcut,
    autotypeShortcut: entry.autotypeShortcut,
    url: entry.url,
    notes: entry.notes,
    tags: entry.tags.join(", "),
    customLogoDataUrl: entry.customLogoDataUrl ?? "",
    favorite: Boolean(entry.favorite),
  };
}
