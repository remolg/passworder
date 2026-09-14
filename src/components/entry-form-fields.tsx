import { type ReactNode, useEffect, useRef, useState } from "react";
import {
  Check,
  ChevronDown,
  Copy,
  Eye,
  EyeOff,
  Folder,
  Globe,
  History,
  ImagePlus,
  Keyboard,
  QrCode,
  ScanLine,
  WandSparkles,
} from "lucide-react";

import { useCopyFeedback } from "@/hooks/use-copy-feedback";
import { ServiceLogoBadge } from "@/components/service-logo-badge";
import { ShortcutCaptureInput } from "@/components/shortcut-capture-input";
import { TotpCode } from "@/components/totp-code";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { Textarea } from "@/components/ui/textarea";
import { useI18n } from "@/lib/i18n";
import { getLogoOption, LOGO_OPTIONS } from "@/lib/logo-catalog";
import { vaultApi } from "@/lib/desktop";
import { getPasswordStrength } from "@/lib/password-strength";
import { isSafeHttpUrl } from "@/lib/safe-url";
import { cn, isMacRuntime } from "@/lib/utils";
import {
  EntryFormValues,
  PasswordHistoryItem,
  ShortcutFormField,
  VaultFolder,
} from "@/types/vault";

interface EntryFormFieldsProps {
  values: EntryFormValues;
  folders?: VaultFolder[];
  passwordHistory?: PasswordHistoryItem[];
  onChange: <K extends keyof EntryFormValues>(
    field: K,
    value: EntryFormValues[K],
  ) => void;
  onCopyPassword?: (value: string) => Promise<boolean>;
  onGeneratePassword?: () => void;
  onOpenUrl?: (url: string) => void;
  isShortcutAvailable?: (shortcut: string, field: ShortcutFormField) => boolean;
  onShortcutRejected?: (messageKey: string) => void;
  onShortcutSuspendChange?: (suspended: boolean) => void;
}

export function EntryFormFields({
  values,
  folders = [],
  passwordHistory = [],
  onChange,
  onCopyPassword,
  onGeneratePassword,
  onOpenUrl,
  isShortcutAvailable,
  onShortcutRejected,
  onShortcutSuspendChange,
}: EntryFormFieldsProps) {
  const { language, t } = useI18n();
  const [showPassword, setShowPassword] = useState(false);
  const [showTotpSecret, setShowTotpSecret] = useState(false);
  const [totpQrBusy, setTotpQrBusy] = useState(false);
  const [logoPickerOpen, setLogoPickerOpen] = useState(false);
  const [folderPickerOpen, setFolderPickerOpen] = useState(false);
  const [historyOpen, setHistoryOpen] = useState(false);
  const folderPickerRef = useRef<HTMLDivElement>(null);
  const customLogoInputRef = useRef<HTMLInputElement>(null);
  const copyFeedback = useCopyFeedback();
  const strength = getPasswordStrength(values.password);
  const passwordCopied = copyFeedback.isCopied("password");
  const locale = language === "tr" ? "tr-TR" : "en-US";
  const selectedLogo = getLogoOption(values.logoId);
  const selectedFolder =
    folders.find((folder) => folder.id === values.folderId) ?? null;

  useEffect(() => {
    if (!folderPickerOpen) {
      return;
    }

    function handlePointerDown(event: PointerEvent) {
      if (!folderPickerRef.current?.contains(event.target as Node)) {
        setFolderPickerOpen(false);
      }
    }

    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setFolderPickerOpen(false);
      }
    }

    document.addEventListener("pointerdown", handlePointerDown);
    document.addEventListener("keydown", handleKeyDown);

    return () => {
      document.removeEventListener("pointerdown", handlePointerDown);
      document.removeEventListener("keydown", handleKeyDown);
    };
  }, [folderPickerOpen]);

  async function handleCopyPassword() {
    if (!onCopyPassword) {
      return;
    }

    const success = await onCopyPassword(values.password);
    if (success) {
      copyFeedback.markCopied("password");
    }
  }

  function handleCustomLogoFile(file: File | undefined) {
    if (!file) {
      return;
    }

    if (!["image/png", "image/jpeg", "image/webp"].includes(file.type)) {
      onShortcutRejected?.("errors.customLogoInvalid");
      return;
    }

    if (file.size > 64 * 1024) {
      onShortcutRejected?.("errors.customLogoTooLarge");
      return;
    }

    const reader = new FileReader();
    reader.onload = () => {
      const result = typeof reader.result === "string" ? reader.result : "";
      onChange("customLogoDataUrl", result);
      onChange("logoId", "");
      setLogoPickerOpen(false);
    };
    reader.readAsDataURL(file);
  }

  function handleLogoSelect(nextLogoId: string) {
    onChange("customLogoDataUrl", "");
    if (values.logoId === nextLogoId) {
      return;
    }

    const currentLogo = getLogoOption(values.logoId);
    onChange("logoId", nextLogoId);

    const nextTags = syncTagsWithLogo(
      values.tags,
      currentLogo?.tag ?? null,
      getLogoOption(nextLogoId)?.tag ?? null,
      locale,
    );

    if (nextTags !== values.tags) {
      onChange("tags", nextTags);
    }

    setLogoPickerOpen(false);
  }

  function handleLogoPickerToggle() {
    setLogoPickerOpen((current) => !current);
    setFolderPickerOpen(false);
  }

  function handleFolderPickerToggle() {
    setFolderPickerOpen((current) => !current);
    setLogoPickerOpen(false);
  }

  function handleFolderSelect(nextFolderId: string) {
    onChange("folderId", nextFolderId);
    setFolderPickerOpen(false);
  }

  function handleShortcutChange(field: ShortcutFormField, value: string) {
    if (!value) {
      onChange(field, "");
      return;
    }

    const otherShortcuts: ShortcutFormField[] = [
      "usernameShortcut",
      "passwordShortcut",
      "totpShortcut",
      "autotypeShortcut",
    ].filter((candidate) => candidate !== field) as ShortcutFormField[];

    if (otherShortcuts.some((candidate) => values[candidate] === value)) {
      onShortcutRejected?.("errors.shortcutDuplicate");
      return;
    }

    if (isShortcutAvailable && !isShortcutAvailable(value, field)) {
      onShortcutRejected?.("errors.shortcutDuplicate");
      return;
    }

    onChange(field, value);
  }

  function handleShortcutRejected(messageKey: string) {
    onShortcutRejected?.(messageKey);
  }

  async function handleTotpQr(source: "clipboard" | "file") {
    if (totpQrBusy) {
      return;
    }

    setTotpQrBusy(true);
    try {
      const result =
        source === "clipboard"
          ? await vaultApi.decodeTotpQrFromClipboard()
          : await vaultApi.decodeTotpQrFromFile();

      if (result.cancelled) {
        return;
      }

      if (result.error) {
        onShortcutRejected?.(result.error);
        return;
      }

      if (result.secret) {
        onChange("totpSecret", result.secret);
      }
    } catch (caughtError) {
      const message =
        caughtError instanceof Error && caughtError.message.startsWith("errors.")
          ? caughtError.message
          : "errors.totpQrNotFound";
      onShortcutRejected?.(message);
    } finally {
      setTotpQrBusy(false);
    }
  }

  return (
    <div className="space-y-5">
      <FieldGroup label={t("fields.service")} htmlFor="service">
        <Input
          id="service"
          value={values.service}
          onChange={(event) => onChange("service", event.target.value)}
          placeholder={t("fields.servicePlaceholder")}
        />
      </FieldGroup>

      <FieldGroup label={t("fields.logo")} htmlFor="logoId">
        <div className="space-y-3">
          <button
            id="logoId"
            type="button"
            onClick={handleLogoPickerToggle}
            className="flex w-full items-center justify-between gap-3 rounded-[14px] border border-white/[0.06] bg-white/[0.02] px-3 py-3 text-left transition-colors hover:border-white/[0.12] hover:bg-white/[0.03]"
          >
            <span className="flex min-w-0 items-center gap-3">
              <ServiceLogoBadge
                service={values.service}
                logoId={values.logoId}
                customLogoDataUrl={values.customLogoDataUrl}
                className="h-10 w-10 shrink-0 rounded-[12px]"
                imageClassName="h-5 w-5"
                fallbackClassName="text-[16px]"
              />
              <span className="min-w-0">
                <span className="block truncate text-[12px] font-medium text-foreground">
                  {selectedLogo?.label ?? t("fields.logoFallback")}
                </span>
              </span>
            </span>
            <ChevronDown
              className={cn(
                "h-4 w-4 shrink-0 text-muted-foreground transition-transform",
                logoPickerOpen && "rotate-180",
              )}
            />
          </button>

          {logoPickerOpen ? (
            <div className="grid grid-cols-5 gap-2 rounded-[16px] border border-white/[0.06] bg-white/[0.02] p-3">
              <LogoPickerButton
                active={!values.logoId}
                label={t("fields.logoFallback")}
                onClick={() => handleLogoSelect("")}
              >
                <ServiceLogoBadge
                  service={values.service}
                  className="rounded-[12px] bg-transparent"
                  imageClassName="h-6 w-6"
                  fallbackClassName="text-[18px]"
                />
              </LogoPickerButton>

              <LogoPickerButton
                active={Boolean(values.customLogoDataUrl)}
                label={t("fields.customLogo")}
                onClick={() => customLogoInputRef.current?.click()}
              >
                {values.customLogoDataUrl ? (
                  <img
                    src={values.customLogoDataUrl}
                    alt=""
                    className="h-6 w-6 object-contain"
                    draggable={false}
                  />
                ) : (
                  <ImagePlus className="h-4 w-4 text-primary" />
                )}
              </LogoPickerButton>
              <input
                ref={customLogoInputRef}
                type="file"
                accept="image/png,image/jpeg,image/webp"
                className="hidden"
                onChange={(event) => {
                  handleCustomLogoFile(event.target.files?.[0]);
                  event.target.value = "";
                }}
              />

              {LOGO_OPTIONS.map((logo) => (
                <LogoPickerButton
                  key={logo.id}
                  active={values.logoId === logo.id}
                  label={logo.label}
                  onClick={() => handleLogoSelect(logo.id)}
                >
                  <img
                    src={logo.src}
                    alt={logo.label}
                    className="h-6 w-6 object-contain"
                    draggable={false}
                  />
                </LogoPickerButton>
              ))}
            </div>
          ) : null}
        </div>
      </FieldGroup>

      {folders.length > 0 ? (
        <FieldGroup label={t("fields.folder")} htmlFor="folderId">
          <div className="relative" ref={folderPickerRef}>
            <button
              id="folderId"
              type="button"
              onClick={handleFolderPickerToggle}
              className={cn(
                "flex h-11 w-full items-center justify-between gap-3 rounded-[12px] border px-3 text-left shadow-[inset_0_0_0_1px_rgba(255,255,255,0.04)] transition-colors focus-visible:outline-none focus-visible:ring-1 focus-visible:ring-ring",
                folderPickerOpen
                  ? "border-primary/55 bg-primary/10"
                  : "border-white/[0.08] bg-white/[0.03] hover:border-white/[0.14] hover:bg-white/[0.04]",
              )}
              aria-haspopup="listbox"
              aria-expanded={folderPickerOpen}
            >
              <span className="flex min-w-0 items-center gap-2.5">
                <span
                  className={cn(
                    "flex h-7 w-7 shrink-0 items-center justify-center rounded-[9px]",
                    selectedFolder
                      ? "bg-primary/12 text-primary"
                      : "bg-white/[0.04] text-muted-foreground",
                  )}
                >
                  <Folder className="h-4 w-4" />
                </span>
                <span className="block min-w-0 truncate text-[13px] font-medium text-foreground">
                  {selectedFolder?.name ?? t("fields.folderNone")}
                </span>
              </span>
              <ChevronDown
                className={cn(
                  "h-4 w-4 shrink-0 text-muted-foreground transition-transform",
                  folderPickerOpen && "rotate-180",
                )}
              />
            </button>

            {folderPickerOpen ? (
              <div
                className="absolute left-0 right-0 top-[calc(100%+0.5rem)] z-30 overflow-hidden rounded-[14px] border border-white/[0.08] bg-[#11182a] p-1.5 shadow-[0_18px_45px_rgba(2,6,23,0.32)]"
                role="listbox"
                aria-labelledby="folderId"
              >
                <FolderOptionButton
                  active={!values.folderId}
                  label={t("fields.folderNone")}
                  onClick={() => handleFolderSelect("")}
                />
                <div className="my-1 h-px bg-white/[0.06]" />
                <div className="max-h-[150px] overflow-y-auto pr-1">
                  {folders.map((folder) => (
                    <FolderOptionButton
                      key={folder.id}
                      active={values.folderId === folder.id}
                      label={folder.name}
                      onClick={() => handleFolderSelect(folder.id)}
                    />
                  ))}
                </div>
              </div>
            ) : null}
          </div>
          <p className="text-[11px] leading-5 text-muted-foreground">
            {t("fields.folderHint")}
          </p>
        </FieldGroup>
      ) : null}

      <FieldGroup label={t("fields.url")} htmlFor="url">
        <div className="relative">
          <Input
            id="url"
            value={values.url}
            onChange={(event) => onChange("url", event.target.value)}
            placeholder={t("fields.urlPlaceholder")}
            className={isSafeHttpUrl(values.url) ? "pr-10" : undefined}
          />
          {isSafeHttpUrl(values.url) && onOpenUrl ? (
            <div className="absolute right-2 top-1/2 -translate-y-1/2">
              <InlineActionButton
                label={t("fields.openUrl")}
                onClick={() => onOpenUrl(values.url.trim())}
              >
                <Globe className="h-3.5 w-3.5" />
              </InlineActionButton>
            </div>
          ) : null}
        </div>
      </FieldGroup>

      <FieldGroup label={t("fields.username")} htmlFor="username">
        <Input
          id="username"
          value={values.username}
          onChange={(event) => onChange("username", event.target.value)}
          placeholder={t("fields.usernamePlaceholder")}
        />
      </FieldGroup>

      <div className="space-y-2">
        <div className="flex items-center justify-between gap-3">
          <Label
            htmlFor="password"
            className="mono-label text-[10px] text-muted-foreground"
          >
            {t("fields.password")}
          </Label>

          {onGeneratePassword ? (
            <button
              type="button"
              onClick={onGeneratePassword}
              className="flex items-center gap-1 text-[11px] font-medium text-primary transition-colors hover:text-primary/85"
            >
              <WandSparkles className="h-3.5 w-3.5" />
              {t("fields.generate")}
            </button>
          ) : null}
        </div>

        <div className="relative">
          <Input
            id="password"
            type={showPassword ? "text" : "password"}
            value={values.password}
            onChange={(event) => onChange("password", event.target.value)}
            placeholder={t("fields.passwordPlaceholder")}
            className="pr-20"
          />

          <div className="absolute right-2 top-1/2 flex -translate-y-1/2 items-center gap-1">
            {onCopyPassword ? (
              <InlineActionButton
                label={t("fields.copyPassword")}
                active={passwordCopied}
                onClick={() => void handleCopyPassword()}
              >
                {passwordCopied ? (
                  <Check className="h-3.5 w-3.5" />
                ) : (
                  <Copy className="h-3.5 w-3.5" />
                )}
              </InlineActionButton>
            ) : null}

            <InlineActionButton
              label={showPassword ? t("fields.hidePassword") : t("fields.showPassword")}
              onClick={() => setShowPassword((current) => !current)}
            >
              {showPassword ? (
                <EyeOff className="h-3.5 w-3.5" />
              ) : (
                <Eye className="h-3.5 w-3.5" />
              )}
            </InlineActionButton>
          </div>
        </div>

        <div className="mt-2 flex items-center justify-between gap-3">
          <div className="flex flex-1 gap-1">
            {Array.from({ length: 4 }, (_, index) => (
              <span
                key={index}
                className={cn(
                  "h-[2px] flex-1 rounded-full bg-white/[0.08]",
                  index < strength.segments && "bg-primary",
                )}
              />
            ))}
          </div>

          <span className="text-[10px] uppercase tracking-[0.14em] text-muted-foreground">
            {t(strength.labelKey)}
          </span>
        </div>

        {passwordHistory.length > 0 ? (
          <div className="mt-3 rounded-[14px] border border-white/[0.06] bg-white/[0.02] p-3">
            <button
              type="button"
              onClick={() => setHistoryOpen((current) => !current)}
              className="flex w-full items-center justify-between gap-2 text-left"
            >
              <span className="inline-flex items-center gap-1.5 text-[11px] font-medium text-foreground">
                <History className="h-3.5 w-3.5 text-primary" />
                {t("fields.passwordHistory")}
              </span>
              <ChevronDown
                className={cn(
                  "h-3.5 w-3.5 text-muted-foreground transition-transform",
                  historyOpen && "rotate-180",
                )}
              />
            </button>
            {historyOpen ? (
              <ul className="mt-3 space-y-2">
                {passwordHistory.map((item, index) => {
                  const historyKey = `history:${index}`;
                  const historyCopied = copyFeedback.isCopied(historyKey);

                  return (
                    <li
                      key={`${item.changedAt}-${index}`}
                      className="rounded-[12px] border border-white/[0.06] bg-white/[0.02] px-3 py-2"
                    >
                      <div className="flex items-center justify-between gap-2">
                        <p className="min-w-0 truncate font-mono text-[12px] text-foreground">
                          {showPassword ? item.password : "\u2022".repeat(Math.max(item.password.length, 8))}
                        </p>
                        <div className="flex shrink-0 items-center gap-1">
                          {onCopyPassword ? (
                            <InlineActionButton
                              label={t("fields.copyPassword")}
                              active={historyCopied}
                              onClick={() => {
                                void onCopyPassword(item.password).then((success) => {
                                  if (success) {
                                    copyFeedback.markCopied(historyKey);
                                  }
                                });
                              }}
                            >
                              {historyCopied ? (
                                <Check className="h-3.5 w-3.5" />
                              ) : (
                                <Copy className="h-3.5 w-3.5" />
                              )}
                            </InlineActionButton>
                          ) : null}
                        </div>
                      </div>
                      <div className="mt-1.5 flex items-center justify-between gap-2">
                        <p className="text-[10px] text-muted-foreground">
                          {new Date(item.changedAt).toLocaleString(locale)}
                        </p>
                        <button
                          type="button"
                          onClick={() => onChange("password", item.password)}
                          className="text-[11px] font-medium text-primary transition-colors hover:text-primary/85"
                        >
                          {t("fields.useHistoryPassword")}
                        </button>
                      </div>
                    </li>
                  );
                })}
              </ul>
            ) : null}
          </div>
        ) : null}
      </div>

      <FieldGroup label={t("fields.totpSecret")} htmlFor="totpSecret">
        <div className="relative">
          <Input
            id="totpSecret"
            type={showTotpSecret ? "text" : "password"}
            value={values.totpSecret}
            onChange={(event) => onChange("totpSecret", event.target.value)}
            placeholder={t("fields.totpSecretPlaceholder")}
            className="pr-10"
            autoComplete="off"
            spellCheck={false}
          />
          <div className="absolute right-2 top-1/2 -translate-y-1/2">
            <InlineActionButton
              label={
                showTotpSecret ? t("fields.hideTotpSecret") : t("fields.showTotpSecret")
              }
              onClick={() => setShowTotpSecret((current) => !current)}
            >
              {showTotpSecret ? (
                <EyeOff className="h-3.5 w-3.5" />
              ) : (
                <Eye className="h-3.5 w-3.5" />
              )}
            </InlineActionButton>
          </div>
        </div>
        <div className="mt-2 flex flex-wrap gap-2">
          <button
            type="button"
            disabled={totpQrBusy}
            onClick={() => void handleTotpQr("clipboard")}
            className="inline-flex h-8 items-center gap-1.5 rounded-[10px] border border-white/[0.08] bg-white/[0.03] px-2.5 text-[11px] font-medium text-foreground transition-colors hover:bg-white/[0.06] disabled:opacity-50"
          >
            <ScanLine className="h-3.5 w-3.5 text-primary" />
            {t("fields.totpPasteQr")}
          </button>
          <button
            type="button"
            disabled={totpQrBusy}
            onClick={() => void handleTotpQr("file")}
            className="inline-flex h-8 items-center gap-1.5 rounded-[10px] border border-white/[0.08] bg-white/[0.03] px-2.5 text-[11px] font-medium text-foreground transition-colors hover:bg-white/[0.06] disabled:opacity-50"
          >
            <QrCode className="h-3.5 w-3.5 text-primary" />
            {t("fields.totpOpenQr")}
          </button>
        </div>
        {values.totpSecret.trim() ? (
          <div className="mt-2 flex items-center justify-between gap-3">
            <p className="text-[11px] leading-5 text-muted-foreground">
              {t("fields.totpCode")}
            </p>
            <TotpCode secret={values.totpSecret} onCopy={onCopyPassword} />
          </div>
        ) : (
          <p className="text-[11px] leading-5 text-muted-foreground">
            {t("fields.totpSecretHint")}
          </p>
        )}
      </FieldGroup>

      <FieldGroup label={t("fields.notes")} htmlFor="notes">
        <Textarea
          id="notes"
          value={values.notes}
          onChange={(event) => onChange("notes", event.target.value)}
          placeholder={t("fields.notesPlaceholder")}
          rows={4}
          className="min-h-[100px] resize-none"
        />
      </FieldGroup>

      <FieldGroup label={t("fields.tags")} htmlFor="tags">
        <Input
          id="tags"
          value={values.tags}
          onChange={(event) => onChange("tags", event.target.value)}
          placeholder={t("fields.tagsPlaceholder")}
        />
        <p className="text-[11px] leading-5 text-muted-foreground">
          {t("fields.tagsHint")}
        </p>
      </FieldGroup>

      <div className="space-y-4 border-t border-white/[0.06] pt-4">
        <div className="flex w-full items-center gap-2.5 text-left">
          <span className="flex min-w-0 items-center gap-2.5">
            <span className="flex h-7 w-7 shrink-0 items-center justify-center text-primary">
              <Keyboard className="h-4 w-4" />
            </span>
            <span className="min-w-0">
              <span className="block truncate text-[13px] font-semibold text-foreground">
                {t("fields.shortcutSection")}
              </span>
              <span className="mt-1 block truncate text-[11px] text-muted-foreground">
                {t("fields.shortcutSectionHint")}
              </span>
            </span>
          </span>
        </div>

        <div className="space-y-4">
          <FieldGroup label={t("fields.usernameShortcut")} htmlFor="usernameShortcut">
            <ShortcutCaptureInput
              id="usernameShortcut"
              value={values.usernameShortcut}
              onChange={(value) => handleShortcutChange("usernameShortcut", value)}
              onFocus={() => onShortcutSuspendChange?.(true)}
              onBlur={() => onShortcutSuspendChange?.(false)}
              onRejected={handleShortcutRejected}
              placeholder={t("fields.shortcutPlaceholder")}
              clearLabel={t("fields.clearShortcut")}
              labels={{
                mouseBack: t("fields.mouseBack"),
                mouseForward: t("fields.mouseForward"),
                mouseMiddle: t("fields.mouseMiddle"),
              }}
            />
          </FieldGroup>

          <FieldGroup label={t("fields.passwordShortcut")} htmlFor="passwordShortcut">
            <ShortcutCaptureInput
              id="passwordShortcut"
              value={values.passwordShortcut}
              onChange={(value) => handleShortcutChange("passwordShortcut", value)}
              onFocus={() => onShortcutSuspendChange?.(true)}
              onBlur={() => onShortcutSuspendChange?.(false)}
              onRejected={handleShortcutRejected}
              placeholder={t("fields.shortcutPlaceholder")}
              clearLabel={t("fields.clearShortcut")}
              labels={{
                mouseBack: t("fields.mouseBack"),
                mouseForward: t("fields.mouseForward"),
                mouseMiddle: t("fields.mouseMiddle"),
              }}
            />
          </FieldGroup>

          <FieldGroup label={t("fields.autotypeShortcut")} htmlFor="autotypeShortcut">
            <ShortcutCaptureInput
              id="autotypeShortcut"
              value={values.autotypeShortcut}
              onChange={(value) => handleShortcutChange("autotypeShortcut", value)}
              onFocus={() => onShortcutSuspendChange?.(true)}
              onBlur={() => onShortcutSuspendChange?.(false)}
              onRejected={handleShortcutRejected}
              placeholder={t("fields.shortcutPlaceholder")}
              clearLabel={t("fields.clearShortcut")}
              labels={{
                mouseBack: t("fields.mouseBack"),
                mouseForward: t("fields.mouseForward"),
                mouseMiddle: t("fields.mouseMiddle"),
              }}
            />
          </FieldGroup>

          <FieldGroup label={t("fields.totpShortcut")} htmlFor="totpShortcut">
            <ShortcutCaptureInput
              id="totpShortcut"
              value={values.totpShortcut}
              onChange={(value) => handleShortcutChange("totpShortcut", value)}
              onFocus={() => onShortcutSuspendChange?.(true)}
              onBlur={() => onShortcutSuspendChange?.(false)}
              onRejected={handleShortcutRejected}
              placeholder={t("fields.shortcutPlaceholder")}
              clearLabel={t("fields.clearShortcut")}
              labels={{
                mouseBack: t("fields.mouseBack"),
                mouseForward: t("fields.mouseForward"),
                mouseMiddle: t("fields.mouseMiddle"),
              }}
            />
          </FieldGroup>

          <p className="text-[11px] leading-5 text-muted-foreground">
            {t(isMacRuntime() ? "fields.shortcutHintMac" : "fields.shortcutHint")}
          </p>
        </div>
      </div>
    </div>
  );
}

function FieldGroup({
  children,
  htmlFor,
  label,
}: {
  children: ReactNode;
  htmlFor: string;
  label: string;
}) {
  return (
    <div className="space-y-2">
      <Label
        htmlFor={htmlFor}
        className="mono-label text-[10px] text-muted-foreground"
      >
        {label}
      </Label>
      {children}
    </div>
  );
}

function InlineActionButton({
  active,
  children,
  label,
  onClick,
}: {
  active?: boolean;
  children: ReactNode;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "flex h-7 w-7 items-center justify-center rounded-[8px] transition-colors",
        active
          ? "bg-primary/12 text-primary"
          : "text-muted-foreground hover:bg-white/[0.04] hover:text-foreground",
      )}
      aria-label={label}
      title={label}
    >
      {children}
    </button>
  );
}

function LogoPickerButton({
  active,
  children,
  label,
  onClick,
}: {
  active?: boolean;
  children: ReactNode;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "flex aspect-square items-center justify-center rounded-[12px] border border-white/[0.06] bg-white/[0.02] transition-colors",
        active
          ? "border-primary/45 bg-primary/10"
          : "hover:border-white/[0.14] hover:bg-white/[0.04]",
      )}
      aria-label={label}
      aria-pressed={active}
      title={label}
    >
      {children}
    </button>
  );
}

function FolderOptionButton({
  active,
  label,
  onClick,
}: {
  active?: boolean;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className={cn(
        "flex h-9 w-full items-center justify-between gap-3 rounded-[10px] px-2.5 text-left text-[13px] transition-colors",
        active
          ? "bg-primary/14 text-foreground"
          : "text-muted-foreground hover:bg-white/[0.04] hover:text-foreground",
      )}
      role="option"
      aria-selected={active}
    >
      <span className="flex min-w-0 items-center gap-2.5">
        <Folder
          className={cn(
            "h-4 w-4 shrink-0",
            active ? "text-primary" : "text-muted-foreground",
          )}
        />
        <span className="truncate">{label}</span>
      </span>
      {active ? <Check className="h-4 w-4 shrink-0 text-primary" /> : null}
    </button>
  );
}

function syncTagsWithLogo(
  tagsValue: string,
  currentTag: string | null,
  nextTag: string | null,
  locale: string,
) {
  if (!currentTag && !nextTag) {
    return tagsValue;
  }

  const tags = tagsValue
    .split(",")
    .map((tag) => tag.trim())
    .filter(Boolean);

  const normalizedTags = tags.map((tag) => tag.toLocaleLowerCase(locale));
  const normalizedCurrentTag = currentTag?.toLocaleLowerCase(locale) ?? null;
  const normalizedNextTag = nextTag?.toLocaleLowerCase(locale) ?? null;

  if (normalizedCurrentTag && normalizedNextTag && normalizedCurrentTag !== normalizedNextTag) {
    const currentIndex = normalizedTags.indexOf(normalizedCurrentTag);
    const nextIndex = normalizedTags.indexOf(normalizedNextTag);

    if (currentIndex !== -1) {
      if (nextIndex !== -1) {
        tags.splice(currentIndex, 1);
      } else {
        tags[currentIndex] = nextTag ?? tags[currentIndex];
      }

      return tags.join(", ");
    }
  }

  if (normalizedNextTag && !normalizedTags.includes(normalizedNextTag)) {
    tags.push(nextTag ?? "");
    return tags.filter(Boolean).join(", ");
  }

  return tagsValue;
}


