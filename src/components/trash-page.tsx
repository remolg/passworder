import { useState } from "react";
import { ArrowLeft, RotateCcw, Trash2 } from "lucide-react";

import { ServiceLogoBadge } from "@/components/service-logo-badge";
import { Button } from "@/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useI18n } from "@/lib/i18n";
import { TrashItem, VaultEntry } from "@/types/vault";

interface TrashPageProps {
  items: TrashItem[];
  busy: boolean;
  onBack: () => void;
  onRestore: (entry: VaultEntry) => void;
  onPurge: (entry: VaultEntry) => void;
  onEmpty: () => void;
}

export function TrashPage({
  items,
  busy,
  onBack,
  onRestore,
  onPurge,
  onEmpty,
}: TrashPageProps) {
  const { language, t } = useI18n();
  const locale = language === "tr" ? "tr-TR" : "en-US";
  const [pendingPurge, setPendingPurge] = useState<VaultEntry | null>(null);
  const [emptyOpen, setEmptyOpen] = useState(false);

  return (
    <section className="flex h-full flex-col overflow-hidden">
      <div className="px-5 pt-4">
        <div className="flex items-center justify-between gap-3">
          <button
            type="button"
            onClick={onBack}
            className="inline-flex items-center gap-1.5 text-[12px] text-muted-foreground transition-colors hover:text-foreground"
          >
            <ArrowLeft className="h-3.5 w-3.5" />
            {t("common.back")}
          </button>
          {items.length > 0 ? (
            <Button
              type="button"
              size="sm"
              variant="destructive"
              disabled={busy}
              onClick={() => setEmptyOpen(true)}
            >
              {t("passwords.emptyTrash")}
            </Button>
          ) : null}
        </div>
        <h2 className="mt-3 text-[14px] font-semibold text-foreground">
          {t("passwords.trash")}
        </h2>
      </div>

      <div className="min-h-0 flex-1 overflow-y-auto px-5 pb-5 pt-4">
        {items.length === 0 ? (
          <div className="flex h-full flex-col items-center justify-center text-center">
            <Trash2 className="h-8 w-8 text-muted-foreground" />
            <p className="mt-4 text-[14px] font-medium text-foreground">
              {t("passwords.trashEmpty")}
            </p>
            <p className="mt-2 max-w-[220px] text-[12px] leading-6 text-muted-foreground">
              {t("passwords.trashEmptyDescription")}
            </p>
          </div>
        ) : (
          <div className="space-y-2">
            {items.map((item) => (
              <div
                key={item.entry.id}
                className="rounded-[14px] border border-white/[0.06] bg-white/[0.02] p-3"
              >
                <div className="flex items-center gap-2.5">
                  <span className="flex h-9 w-9 shrink-0 overflow-hidden rounded-[10px]">
                    <ServiceLogoBadge
                      service={item.entry.service}
                      logoId={item.entry.logoId}
                      customLogoDataUrl={item.entry.customLogoDataUrl}
                      imageClassName="h-5 w-5"
                      fallbackClassName="text-[14px]"
                    />
                  </span>
                  <div className="min-w-0 flex-1">
                    <p className="truncate text-[13px] font-medium text-foreground">
                      {item.entry.service}
                    </p>
                    <p className="truncate text-[11px] text-muted-foreground">
                      {new Date(item.deletedAt).toLocaleString(locale)}
                    </p>
                  </div>
                </div>
                <div className="mt-3 flex gap-2">
                  <Button
                    type="button"
                    size="sm"
                    className="flex-1"
                    disabled={busy}
                    onClick={() => onRestore(item.entry)}
                  >
                    <RotateCcw className="h-3.5 w-3.5" />
                    {t("passwords.restoreEntry")}
                  </Button>
                  <Button
                    type="button"
                    size="sm"
                    variant="destructive"
                    className="flex-1"
                    disabled={busy}
                    onClick={() => setPendingPurge(item.entry)}
                  >
                    <Trash2 className="h-3.5 w-3.5" />
                    {t("passwords.purgeEntry")}
                  </Button>
                </div>
              </div>
            ))}
          </div>
        )}
      </div>

      <Dialog open={Boolean(pendingPurge)} onOpenChange={(open) => !open && setPendingPurge(null)}>
        <DialogContent className="gap-0 p-0">
          <DialogHeader className="px-5 py-5 pr-12">
            <DialogTitle className="text-[15px] font-semibold">
              {t("dialog.purgeEntryTitle")}
            </DialogTitle>
            <DialogDescription className="text-[12px] leading-6 text-muted-foreground">
              {pendingPurge
                ? t("dialog.purgeEntryConfirm", { service: pendingPurge.service })
                : ""}
            </DialogDescription>
          </DialogHeader>
          <DialogFooter className="border-t border-white/[0.05] px-5 py-4">
            <Button type="button" variant="ghost" onClick={() => setPendingPurge(null)}>
              {t("common.cancel")}
            </Button>
            <Button
              type="button"
              variant="destructive"
              disabled={busy || !pendingPurge}
              onClick={() => {
                if (!pendingPurge) {
                  return;
                }
                onPurge(pendingPurge);
                setPendingPurge(null);
              }}
            >
              {t("passwords.purgeEntry")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>

      <Dialog open={emptyOpen} onOpenChange={setEmptyOpen}>
        <DialogContent className="gap-0 p-0">
          <DialogHeader className="px-5 py-5 pr-12">
            <DialogTitle className="text-[15px] font-semibold">
              {t("dialog.emptyTrashTitle")}
            </DialogTitle>
            <DialogDescription className="text-[12px] leading-6 text-muted-foreground">
              {t("dialog.emptyTrashConfirm")}
            </DialogDescription>
          </DialogHeader>
          <DialogFooter className="border-t border-white/[0.05] px-5 py-4">
            <Button type="button" variant="ghost" onClick={() => setEmptyOpen(false)}>
              {t("common.cancel")}
            </Button>
            <Button
              type="button"
              variant="destructive"
              disabled={busy}
              onClick={() => {
                onEmpty();
                setEmptyOpen(false);
              }}
            >
              {t("passwords.emptyTrash")}
            </Button>
          </DialogFooter>
        </DialogContent>
      </Dialog>
    </section>
  );
}
