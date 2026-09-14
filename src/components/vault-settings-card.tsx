import { type ReactNode, useEffect, useMemo, useRef, useState } from "react";
import {
  type LucideIcon,
  Check,
  ChevronDown,
  ClipboardCheck,
  Code2,
  Download,
  FolderOpen,
  Globe,
  HardDrive,
  Keyboard,
  LockKeyhole,
  Pin,
  ShieldCheck,
  TimerReset,
  Trash2,
  Upload,
} from "lucide-react";

import { ShortcutCaptureInput } from "@/components/shortcut-capture-input";
import { Button } from "@/components/ui/button";
import { Switch } from "@/components/ui/switch";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { Input } from "@/components/ui/input";
import { Label } from "@/components/ui/label";
import { appWindow } from "@/lib/desktop";
import { type TranslationKey, isTranslationKey, useI18n } from "@/lib/i18n";
import { cn, isMacRuntime } from "@/lib/utils";
import { WindowAnchor } from "@/types/desktop";
import { VaultSettings } from "@/types/vault";

const WINDOW_ANCHOR_OPTIONS: Array<{
  value: WindowAnchor;
  labelKey: TranslationKey;
  className: string;
}> = [
  {
    value: "top-left",
    labelKey: "settings.windowAnchorTopLeft",
    className: "top-2 left-2",
  },
  {
    value: "top-center",
    labelKey: "settings.windowAnchorTopCenter",
    className: "top-2 left-1/2 -translate-x-1/2",
  },
  {
    value: "top-right",
    labelKey: "settings.windowAnchorTopRight",
    className: "top-2 right-2",
  },
  {
    value: "center-left",
    labelKey: "settings.windowAnchorCenterLeft",
    className: "top-1/2 left-2 -translate-y-1/2",
  },
  {
    value: "center",
    labelKey: "settings.windowAnchorCenter",
    className: "top-1/2 left-1/2 -translate-x-1/2 -translate-y-1/2",
  },
  {
    value: "center-right",
    labelKey: "settings.windowAnchorCenterRight",
    className: "top-1/2 right-2 -translate-y-1/2",
  },
  {
    value: "bottom-left",
    labelKey: "settings.windowAnchorBottomLeft",
    className: "bottom-2 left-2",
  },
  {
    value: "bottom-center",
    labelKey: "settings.windowAnchorBottomCenter",
    className: "bottom-2 left-1/2 -translate-x-1/2",
  },
  {
    value: "bottom-right",
    labelKey: "settings.windowAnchorBottomRight",
    className: "bottom-2 right-2",
  },
];

const MIN_NEW_PASSWORD_LENGTH = 8;

type SettingsTabId = "general" | "window" | "security" | "backup";

const SETTINGS_TABS: Array<{
  id: SettingsTabId;
  labelKey: TranslationKey;
  icon: LucideIcon;
}> = [
  { id: "general", labelKey: "settings.tabGeneral", icon: Globe },
  { id: "window", labelKey: "settings.tabWindow", icon: Pin },
  { id: "security", labelKey: "settings.tabSecurity", icon: ShieldCheck },
  { id: "backup", labelKey: "settings.tabBackup", icon: HardDrive },
];

interface VaultSettingsCardProps {
  busy?: boolean;
  settings: VaultSettings;
  storagePath?: string;
  usedShortcuts?: string[];
  onExport?: (
    password: string,
    masterPassword: string,
  ) => void | Promise<unknown>;
  onImport?: (
    password: string | undefined,
    masterPassword: string,
  ) => void | Promise<unknown>;
  onImportExternal?: (masterPassword: string) => void | Promise<unknown>;
  onChangeMasterPassword?: (
    currentPassword: string,
    nextPassword: string,
  ) => Promise<boolean> | boolean;
  onChange: (settings: VaultSettings) => void;
  onShowShortcutChange?: (shortcut: string) => void;
  onShortcutSuspendChange?: (suspended: boolean) => void;
  trashCount?: number;
  onOpenTrash?: () => void;
}

export function VaultSettingsCard({
  busy,
  settings,
  storagePath,
  usedShortcuts = [],
  onExport,
  onImport,
  onImportExternal,
  onChangeMasterPassword,
  onChange,
  onShowShortcutChange,
  onShortcutSuspendChange,
  trashCount = 0,
  onOpenTrash,
}: VaultSettingsCardProps) {
  const { language, t } = useI18n();
  const compactTitle = language === "tr" ? "Ayarlar" : "Settings";
  const [activeTab, setActiveTab] = useState<SettingsTabId>("general");
  const settingsContentRef = useRef<HTMLDivElement | null>(null);
  const [windowAnchor, setWindowAnchor] = useState<WindowAnchor | null>(null);
  const [windowLocked, setWindowLocked] = useState(false);
  const [showShortcut, setShowShortcut] = useState("");
  const [showShortcutError, setShowShortcutError] = useState<TranslationKey | null>(
    null,
  );
  const [developerMode, setDeveloperMode] = useState(false);
  const [developerModeAvailable, setDeveloperModeAvailable] = useState(false);
  const [openAtLogin, setOpenAtLogin] = useState(true);
  const [currentPassword, setCurrentPassword] = useState("");
  const [nextPassword, setNextPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [passwordError, setPasswordError] = useState<TranslationKey | null>(null);
  const [exportDialogOpen, setExportDialogOpen] = useState(false);
  const [importDialogOpen, setImportDialogOpen] = useState(false);
  const [externalImportDialogOpen, setExternalImportDialogOpen] = useState(false);
  const [externalImportMasterPassword, setExternalImportMasterPassword] = useState("");
  const [externalImportError, setExternalImportError] = useState<TranslationKey | null>(
    null,
  );
  const [exportPassword, setExportPassword] = useState("");
  const [exportPasswordConfirm, setExportPasswordConfirm] = useState("");
  const [exportMasterPassword, setExportMasterPassword] = useState("");
  const [importPassword, setImportPassword] = useState("");
  const [importMasterPassword, setImportMasterPassword] = useState("");
  const [exportError, setExportError] = useState<TranslationKey | null>(null);
  const [importError, setImportError] = useState<TranslationKey | null>(null);
  const autoLockOptions = useMemo(
    () =>
      [1, 3, 5, 10, 15, 30].map((minutes) => ({
        value: minutes,
        label: t("common.minutesShort", { count: minutes }),
      })),
    [t],
  );
  const clipboardOptions = useMemo(
    () =>
      [15, 30, 45, 60, 90, 120].map((seconds) => ({
        value: seconds,
        label: t("common.secondsShort", { count: seconds }),
      })),
    [t],
  );
  const languageOptions = useMemo(
    () => [
      { value: "en" as const, label: t("common.english") },
      { value: "tr" as const, label: t("common.turkish") },
    ],
    [t],
  );

  useEffect(() => {
    settingsContentRef.current?.scrollTo({ top: 0 });
  }, [activeTab]);

  const canPinWindow = appWindow.supportsAnchor();
  const canLockWindow = appWindow.supportsWindowLock();
  const canAssignShowShortcut = appWindow.supportsShowShortcut();
  const canToggleDeveloperMode = developerModeAvailable;
  const canToggleOpenAtLogin = appWindow.supportsOpenAtLogin();

  useEffect(() => {
    if (!canPinWindow) {
      return;
    }

    let cancelled = false;

    void appWindow.getAnchor().then((anchor) => {
      if (!cancelled) {
        setWindowAnchor(anchor);
      }
    });

    const unsubscribe = appWindow.subscribeAnchor((anchor) => {
      if (!cancelled) {
        setWindowAnchor(anchor);
      }
    });

    return () => {
      cancelled = true;
      unsubscribe();
    };
  }, [canPinWindow]);

  useEffect(() => {
    if (!canLockWindow) {
      return;
    }

    let cancelled = false;

    void appWindow.getWindowLocked().then((locked) => {
      if (!cancelled) {
        setWindowLocked(locked);
      }
    });

    const unsubscribe = appWindow.subscribeWindowLock((locked) => {
      if (!cancelled) {
        setWindowLocked(locked);
      }
    });

    return () => {
      cancelled = true;
      unsubscribe();
    };
  }, [canLockWindow]);

  useEffect(() => {
    if (!canAssignShowShortcut) {
      return;
    }

    let cancelled = false;

    void appWindow.getShowShortcut().then((shortcut) => {
      if (!cancelled) {
        setShowShortcut(shortcut);
      }
    });

    return () => {
      cancelled = true;
    };
  }, [canAssignShowShortcut]);

  useEffect(() => {
    let cancelled = false;

    void appWindow.isDeveloperModeAvailable().then((available) => {
      if (!cancelled) {
        setDeveloperModeAvailable(available);
      }
    });

    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    if (!canToggleOpenAtLogin) {
      return;
    }

    let cancelled = false;

    void appWindow.getOpenAtLogin().then((enabled) => {
      if (!cancelled) {
        setOpenAtLogin(enabled);
      }
    });

    return () => {
      cancelled = true;
    };
  }, [canToggleOpenAtLogin]);

  useEffect(() => {
    if (!canToggleDeveloperMode) {
      return;
    }

    let cancelled = false;

    void appWindow.getDeveloperMode().then((enabled) => {
      if (!cancelled) {
        setDeveloperMode(enabled);
      }
    });

    return () => {
      cancelled = true;
    };
  }, [canToggleDeveloperMode]);

  async function handleWindowAnchorChange(anchor: WindowAnchor) {
    setWindowAnchor(anchor);
    await appWindow.setAnchor(anchor);
  }

  async function handleWindowLockChange(locked: boolean) {
    const previous = windowLocked;
    setWindowLocked(locked);

    try {
      const nextLocked = await appWindow.setWindowLocked(locked);
      setWindowLocked(nextLocked);
    } catch {
      setWindowLocked(previous);
    }
  }

  async function handleDeveloperModeChange(enabled: boolean) {
    const previous = developerMode;
    setDeveloperMode(enabled);

    try {
      const nextMode = await appWindow.setDeveloperMode(enabled);
      setDeveloperMode(nextMode);
    } catch {
      setDeveloperMode(previous);
    }
  }

  async function handleShowShortcutChange(shortcut: string) {
    setShowShortcutError(null);

    if (shortcut && usedShortcuts.includes(shortcut)) {
      setShowShortcutError("errors.shortcutDuplicate");
      return;
    }

    try {
      const nextShortcut = await appWindow.setShowShortcut(shortcut);
      setShowShortcut(nextShortcut);
      onShowShortcutChange?.(nextShortcut);
    } catch (error) {
      const message = error instanceof Error ? error.message : String(error);
      const errorKey = message.match(/(?:errors|notice)\.[A-Za-z0-9]+/)?.[0];
      const resolvedKey =
        errorKey === "errors.showShortcutNeedsModifier" && isMacRuntime()
          ? "errors.showShortcutNeedsModifierMac"
          : errorKey;
      setShowShortcutError(
        resolvedKey && isTranslationKey(resolvedKey) ? resolvedKey : "errors.unexpected",
      );
    }
  }

  async function handleMasterPasswordSubmit() {
    setPasswordError(null);

    if (!currentPassword.trim()) {
      setPasswordError("errors.currentPasswordRequired");
      return;
    }

    if (!nextPassword.trim()) {
      setPasswordError("errors.newMasterPasswordRequired");
      return;
    }

    if (nextPassword.length < MIN_NEW_PASSWORD_LENGTH) {
      setPasswordError("errors.masterPasswordTooShort");
      return;
    }

    if (nextPassword !== confirmPassword) {
      setPasswordError("errors.masterPasswordMismatch");
      return;
    }

    const success = await onChangeMasterPassword?.(currentPassword, nextPassword);
    if (!success) {
      return;
    }

    setCurrentPassword("");
    setNextPassword("");
    setConfirmPassword("");
    setPasswordError(null);
  }

  function resetExportDialog() {
    setExportPassword("");
    setExportPasswordConfirm("");
    setExportMasterPassword("");
    setExportError(null);
  }

  function resetImportDialog() {
    setImportPassword("");
    setImportMasterPassword("");
    setImportError(null);
  }

  async function handleExportSubmit() {
    setExportError(null);

    if (!exportMasterPassword.trim()) {
      setExportError("errors.currentPasswordRequired");
      return;
    }

    if (!exportPassword.trim()) {
      setExportError("errors.exportPasswordRequired");
      return;
    }

    if (exportPassword.length < MIN_NEW_PASSWORD_LENGTH) {
      setExportError("errors.exportPasswordTooShort");
      return;
    }

    if (exportPassword !== exportPasswordConfirm) {
      setExportError("errors.exportPasswordMismatch");
      return;
    }

    const result = await onExport?.(exportPassword, exportMasterPassword);
    if (result === false) {
      return;
    }

    const failure = transferResultError(result);
    if (failure) {
      setExportError(failure);
      return;
    }

    resetExportDialog();
    setExportDialogOpen(false);
  }

  async function handleImportSubmit() {
    setImportError(null);

    if (!importMasterPassword.trim()) {
      setImportError("errors.currentPasswordRequired");
      return;
    }

    const result = await onImport?.(importPassword, importMasterPassword);
    if (result === false) {
      return;
    }

    const failure = transferResultError(result);
    if (failure) {
      setImportError(failure);
      return;
    }

    resetImportDialog();
    setImportDialogOpen(false);
  }

  async function handleExternalImportSubmit() {
    setExternalImportError(null);

    if (!externalImportMasterPassword.trim()) {
      setExternalImportError("errors.currentPasswordRequired");
      return;
    }

    const result = await onImportExternal?.(externalImportMasterPassword);
    if (result === false) {
      return;
    }

    const failure = transferResultError(result);
    if (failure) {
      setExternalImportError(failure);
      return;
    }

    setExternalImportMasterPassword("");
    setExternalImportDialogOpen(false);
  }

  return (
    <section className="flex h-full flex-col overflow-hidden">
      <div className="px-5 pt-4">
        <h2 className="text-[14px] font-semibold text-foreground">
          {compactTitle}
        </h2>
      </div>

      <div
        className="mx-5 mt-3 grid grid-cols-4 gap-1 rounded-[14px] border border-white/[0.06] bg-white/[0.03] p-1"
        role="tablist"
        aria-label={compactTitle}
      >
        {SETTINGS_TABS.map((tab) => {
          const Icon = tab.icon;
          const active = activeTab === tab.id;

          return (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={active}
              onClick={() => setActiveTab(tab.id)}
              className={cn(
                "flex flex-col items-center justify-center gap-1 rounded-[10px] px-1 py-2 text-[10px] font-medium leading-tight transition-colors",
                active
                  ? "bg-primary text-primary-foreground shadow-[0_8px_18px_rgba(99,102,241,0.22)]"
                  : "text-muted-foreground hover:bg-white/[0.04] hover:text-foreground",
              )}
            >
              <Icon className="h-3.5 w-3.5" />
              {t(tab.labelKey)}
            </button>
          );
        })}
      </div>

      <div
        ref={settingsContentRef}
        className="min-h-0 flex-1 overflow-y-auto px-5 pb-5"
      >
        {activeTab === "general" ? (
          <div className="divide-y divide-white/[0.05]">
            <SettingRow
              icon={<TimerReset className="h-4 w-4" />}
              label={t("settings.autoLockLabel")}
            >
              <SettingsSelect
                value={settings.autoLockMinutes}
                options={autoLockOptions}
                onChange={(value) =>
                  onChange({
                    ...settings,
                    autoLockMinutes: value,
                  })
                }
              />
            </SettingRow>

            <SettingRow
              icon={<ClipboardCheck className="h-4 w-4" />}
              label={t("settings.clipboardLabel")}
            >
              <SettingsSelect
                value={settings.clipboardClearSeconds}
                options={clipboardOptions}
                onChange={(value) =>
                  onChange({
                    ...settings,
                    clipboardClearSeconds: value,
                  })
                }
              />
            </SettingRow>

            <SettingRow
              icon={<Keyboard className="h-4 w-4" />}
              label={t("settings.autotypeDelayLabel")}
            >
              <SettingsSelect
                value={settings.autotypeDelayMs}
                options={[250, 500, 1000, 2000].map((value) => ({
                  value,
                  label: t("settings.autotypeDelayMs", { count: value }),
                }))}
                onChange={(value) =>
                  onChange({
                    ...settings,
                    autotypeDelayMs: value,
                  })
                }
              />
            </SettingRow>

            <SettingRow
              icon={<Keyboard className="h-4 w-4" />}
              label={t("settings.autotypeEnterLabel")}
            >
              <Switch
                checked={settings.autotypePressEnter}
                onCheckedChange={(checked) =>
                  onChange({
                    ...settings,
                    autotypePressEnter: checked,
                  })
                }
                className="border-white/10 bg-white/[0.1] data-[state=checked]:border-primary data-[state=checked]:bg-primary"
              />
            </SettingRow>

            {canToggleOpenAtLogin ? (
              <SettingRow
                icon={<TimerReset className="h-4 w-4" />}
                label={t("settings.openAtLoginLabel")}
              >
                <Switch
                  checked={openAtLogin}
                  onCheckedChange={(checked) => {
                    setOpenAtLogin(checked);
                    void appWindow.setOpenAtLogin(checked);
                  }}
                  className="border-white/10 bg-white/[0.1] data-[state=checked]:border-primary data-[state=checked]:bg-primary"
                />
              </SettingRow>
            ) : null}

            <SettingRow
              icon={<Globe className="h-4 w-4" />}
              label={t("settings.languageLabel")}
            >
              <SettingsSelect
                value={settings.language}
                options={languageOptions}
                onChange={(value) =>
                  onChange({
                    ...settings,
                    language: value,
                  })
                }
              />
            </SettingRow>

            {onOpenTrash ? (
              <SettingRow
                icon={<Trash2 className="h-4 w-4" />}
                label={t("settings.trashLabel")}
                description={t("settings.trashDescription")}
                trailing={
                  <Button
                    type="button"
                    size="sm"
                    variant="outline"
                    onClick={onOpenTrash}
                  >
                    {t("settings.openTrash")}
                    {trashCount > 0 ? (
                      <span className="ml-1 text-primary">{trashCount}</span>
                    ) : null}
                  </Button>
                }
              />
            ) : null}
          </div>
        ) : null}

        {activeTab === "window" ? (
          <div className="divide-y divide-white/[0.05]">
            {canPinWindow ? (
              <SettingRow
                icon={<Pin className="h-4 w-4" />}
                label={t("settings.windowPositionLabel")}
              >
                <WindowAnchorPicker
                  value={windowAnchor}
                  onChange={(value) => {
                    void handleWindowAnchorChange(value);
                  }}
                />
              </SettingRow>
            ) : null}

            {canLockWindow ? (
              <SettingRow
                icon={<LockKeyhole className="h-4 w-4" />}
                label={t("settings.windowLockLabel")}
                description={t("settings.windowLockDescription")}
                trailing={
                  <Switch
                    checked={windowLocked}
                    onCheckedChange={(checked) => {
                      void handleWindowLockChange(checked);
                    }}
                    aria-label={t("settings.windowLockLabel")}
                    className="border-white/10 bg-white/[0.1] data-[state=checked]:border-primary data-[state=checked]:bg-primary"
                  />
                }
              />
            ) : null}

            {canAssignShowShortcut ? (
              <SettingRow
                icon={<Keyboard className="h-4 w-4" />}
                label={t("settings.showShortcutLabel")}
              >
                <div className="space-y-3">
                  <ShortcutCaptureInput
                    id="settings-show-shortcut"
                    allowMouse={false}
                    value={showShortcut}
                    onChange={(value) => {
                      void handleShowShortcutChange(value);
                    }}
                    onRejected={(messageKey) => {
                      if (isTranslationKey(messageKey)) {
                        setShowShortcutError(messageKey);
                      }
                    }}
                    onFocus={() => onShortcutSuspendChange?.(true)}
                    onBlur={() => onShortcutSuspendChange?.(false)}
                    placeholder={t("settings.showShortcutPlaceholder")}
                    clearLabel={t("fields.clearShortcut")}
                  />
                  <p className="text-[11px] leading-5 text-muted-foreground">
                    {t(
                      isMacRuntime()
                        ? "settings.showShortcutHintMac"
                        : "settings.showShortcutHint",
                    )}
                  </p>
                  {showShortcutError ? (
                    <p className="text-[12px] text-destructive">{t(showShortcutError)}</p>
                  ) : null}
                </div>
              </SettingRow>
            ) : null}
          </div>
        ) : null}

        {activeTab === "security" ? (
          <div>
            {canToggleDeveloperMode ? (
              <div className="divide-y divide-white/[0.05]">
                <SettingRow
                  icon={<Code2 className="h-4 w-4" />}
                  label={t("settings.developerModeLabel")}
                  description={t("settings.developerModeDescription")}
                  trailing={
                    <Switch
                      checked={developerMode}
                      onCheckedChange={(checked) => {
                        void handleDeveloperModeChange(checked);
                      }}
                      aria-label={t("settings.developerModeLabel")}
                      className="border-white/10 bg-white/[0.1] data-[state=checked]:border-primary data-[state=checked]:bg-primary"
                    />
                  }
                />
              </div>
            ) : null}

            <div className={canToggleDeveloperMode ? "mt-2 pt-5" : "pt-5"}>
              <div className="flex items-center gap-2">
                <LockKeyhole className="h-4 w-4 text-primary" />
                <p className="mono-label text-[10px] text-muted-foreground">
                  {t("settings.masterPasswordLabel")}
                </p>
              </div>
              <p className="mt-3 text-[12px] leading-6 text-foreground/88">
                {t("settings.masterPasswordDescription")}
              </p>

              <form
                className="mt-4 space-y-3"
                onSubmit={(event) => {
                  event.preventDefault();
                  void handleMasterPasswordSubmit();
                }}
              >
                <PasswordField
                  id="settings-current-password"
                  label={t("settings.currentPasswordLabel")}
                  value={currentPassword}
                  placeholder={t("settings.currentPasswordPlaceholder")}
                  disabled={busy}
                  onChange={(value) => {
                    setCurrentPassword(value);
                    if (passwordError) {
                      setPasswordError(null);
                    }
                  }}
                />

                <PasswordField
                  id="settings-new-password"
                  label={t("settings.newPasswordLabel")}
                  value={nextPassword}
                  placeholder={t("settings.newPasswordPlaceholder")}
                  disabled={busy}
                  onChange={(value) => {
                    setNextPassword(value);
                    if (passwordError) {
                      setPasswordError(null);
                    }
                  }}
                />

                <PasswordField
                  id="settings-confirm-password"
                  label={t("settings.confirmNewPasswordLabel")}
                  value={confirmPassword}
                  placeholder={t("settings.confirmNewPasswordPlaceholder")}
                  disabled={busy}
                  onChange={(value) => {
                    setConfirmPassword(value);
                    if (passwordError) {
                      setPasswordError(null);
                    }
                  }}
                />

                {passwordError ? (
                  <p className="text-[12px] text-destructive">{t(passwordError)}</p>
                ) : null}

                <Button
                  type="submit"
                  className="w-full"
                  disabled={busy || !onChangeMasterPassword}
                >
                  <LockKeyhole className="h-4 w-4" />
                  {t("settings.changePassword")}
                </Button>
              </form>
            </div>
          </div>
        ) : null}

        {activeTab === "backup" ? (
          <div>
            <div className="pt-5">
              <div className="flex items-center gap-2">
                <ShieldCheck className="h-4 w-4 text-primary" />
                <p className="mono-label text-[10px] text-muted-foreground">
                  {t("settings.transferLabel")}
                </p>
              </div>

              <p className="mt-3 text-[12px] leading-6 text-foreground/88">
                {t("settings.transferDescription")}
              </p>

              <div className="mt-4 space-y-3">
                <TransferActionCard
                  icon={<Download className="h-4 w-4" />}
                  title={t("settings.exportEntries")}
                  disabled={busy}
                  onClick={() => {
                    resetExportDialog();
                    setExportDialogOpen(true);
                  }}
                />

                <TransferActionCard
                  icon={<Upload className="h-4 w-4" />}
                  title={t("settings.importEntries")}
                  disabled={busy}
                  onClick={() => {
                    resetImportDialog();
                    setImportDialogOpen(true);
                  }}
                />

                <TransferActionCard
                  icon={<Upload className="h-4 w-4" />}
                  title={t("settings.importExternal")}
                  disabled={busy}
                  onClick={() => {
                    setExternalImportMasterPassword("");
                    setExternalImportError(null);
                    setExternalImportDialogOpen(true);
                  }}
                />
              </div>
            </div>

            <div className="mt-6 h-px bg-white/[0.05]" />

            <div className="pt-5">
              <div className="flex items-center gap-2">
                <HardDrive className="h-4 w-4 text-primary" />
                <p className="mono-label text-[10px] text-muted-foreground">
                  {t("settings.storagePathLabel")}
                </p>
              </div>
              <p className="mt-3 text-[12px] leading-6 text-foreground/88">
                {t("settings.storageEncryptedDescription")}
              </p>
              <Button
                type="button"
                variant="secondary"
                className="mt-4 w-full"
                onClick={() => {
                  void appWindow.revealStorage();
                }}
              >
                <FolderOpen className="h-4 w-4" />
                {t("settings.openVaultFolder")}
              </Button>
            </div>
          </div>
        ) : null}
      </div>

      <Dialog
        open={exportDialogOpen}
        onOpenChange={(open) => {
          setExportDialogOpen(open);
          if (!open) {
            resetExportDialog();
          }
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("settings.exportDialogTitle")}</DialogTitle>
            <DialogDescription>
              {t("settings.exportDialogDescription")}
            </DialogDescription>
          </DialogHeader>

          <form
            className="space-y-3"
            onSubmit={(event) => {
              event.preventDefault();
              void handleExportSubmit();
            }}
          >
            <PasswordField
              id="export-master-password"
              label={t("settings.exportMasterPasswordLabel")}
              value={exportMasterPassword}
              placeholder={t("settings.exportMasterPasswordPlaceholder")}
              disabled={busy}
              onChange={(value) => {
                setExportMasterPassword(value);
                if (exportError) {
                  setExportError(null);
                }
              }}
            />

            <PasswordField
              id="export-backup-password"
              label={t("settings.exportPasswordLabel")}
              value={exportPassword}
              placeholder={t("settings.exportPasswordPlaceholder")}
              disabled={busy}
              onChange={(value) => {
                setExportPassword(value);
                if (exportError) {
                  setExportError(null);
                }
              }}
            />

            <PasswordField
              id="export-backup-password-confirm"
              label={t("settings.exportPasswordConfirmLabel")}
              value={exportPasswordConfirm}
              placeholder={t("settings.exportPasswordConfirmPlaceholder")}
              disabled={busy}
              onChange={(value) => {
                setExportPasswordConfirm(value);
                if (exportError) {
                  setExportError(null);
                }
              }}
            />

            {exportError ? (
              <p className="text-[12px] text-destructive" role="alert">
                {t(exportError)}
              </p>
            ) : null}

            <DialogFooter>
              <Button type="submit" disabled={busy || !onExport} className="w-full">
                {t("settings.exportConfirm")}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <Dialog
        open={importDialogOpen}
        onOpenChange={(open) => {
          setImportDialogOpen(open);
          if (!open) {
            resetImportDialog();
          }
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("settings.importDialogTitle")}</DialogTitle>
            <DialogDescription>
              {t("settings.importDialogDescription")}
            </DialogDescription>
          </DialogHeader>

          <form
            className="space-y-3"
            onSubmit={(event) => {
              event.preventDefault();
              void handleImportSubmit();
            }}
          >
            <p className="text-[12px] leading-5 text-muted-foreground">
              {t("settings.importUnencryptedWarning")}
            </p>

            <PasswordField
              id="import-master-password"
              label={t("settings.importMasterPasswordLabel")}
              value={importMasterPassword}
              placeholder={t("settings.importMasterPasswordPlaceholder")}
              disabled={busy}
              onChange={(value) => {
                setImportMasterPassword(value);
                if (importError) {
                  setImportError(null);
                }
              }}
            />

            <PasswordField
              id="import-backup-password"
              label={t("settings.importPasswordLabel")}
              value={importPassword}
              placeholder={t("settings.importPasswordPlaceholder")}
              disabled={busy}
              onChange={(value) => {
                setImportPassword(value);
                if (importError) {
                  setImportError(null);
                }
              }}
            />

            {importError ? (
              <p className="text-[12px] text-destructive" role="alert">
                {t(importError)}
              </p>
            ) : null}

            <DialogFooter>
              <Button type="submit" disabled={busy || !onImport} className="w-full">
                {t("settings.importConfirm")}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>

      <Dialog
        open={externalImportDialogOpen}
        onOpenChange={(open) => {
          setExternalImportDialogOpen(open);
          if (!open) {
            setExternalImportMasterPassword("");
            setExternalImportError(null);
          }
        }}
      >
        <DialogContent>
          <DialogHeader>
            <DialogTitle>{t("settings.importExternalDialogTitle")}</DialogTitle>
            <DialogDescription>
              {t("settings.importExternalDialogDescription")}
            </DialogDescription>
          </DialogHeader>
          <form
            className="space-y-3"
            onSubmit={(event) => {
              event.preventDefault();
              void handleExternalImportSubmit();
            }}
          >
            <PasswordField
              id="external-import-master-password"
              label={t("settings.importMasterPasswordLabel")}
              value={externalImportMasterPassword}
              placeholder={t("settings.importMasterPasswordPlaceholder")}
              disabled={busy}
              onChange={(value) => {
                setExternalImportMasterPassword(value);
                if (externalImportError) {
                  setExternalImportError(null);
                }
              }}
            />
            {externalImportError ? (
              <p className="text-[12px] text-destructive" role="alert">
                {t(externalImportError)}
              </p>
            ) : null}
            <DialogFooter>
              <Button
                type="submit"
                disabled={busy || !onImportExternal}
                className="w-full"
              >
                {t("settings.importExternalConfirm")}
              </Button>
            </DialogFooter>
          </form>
        </DialogContent>
      </Dialog>
    </section>
  );
}

function transferResultError(result: unknown): TranslationKey | null {
  if (typeof result !== "string") {
    return null;
  }

  return isTranslationKey(result) ? result : "errors.unexpected";
}

function PasswordField({
  disabled,
  id,
  label,
  onChange,
  placeholder,
  value,
}: {
  disabled?: boolean;
  id: string;
  label: string;
  onChange: (value: string) => void;
  placeholder: string;
  value: string;
}) {
  return (
    <div className="space-y-2">
      <Label htmlFor={id} className="mono-label text-[10px] text-muted-foreground">
        {label}
      </Label>
      <Input
        id={id}
        type="password"
        value={value}
        placeholder={placeholder}
        disabled={disabled}
        onChange={(event) => onChange(event.target.value)}
      />
    </div>
  );
}

function TransferActionCard({
  disabled,
  icon,
  onClick,
  title,
}: {
  disabled?: boolean;
  icon: ReactNode;
  onClick: () => void;
  title: string;
}) {
  return (
    <button
      type="button"
      disabled={disabled}
      onClick={onClick}
      className="flex min-h-[44px] w-full items-center gap-3 rounded-[12px] px-3 text-left text-foreground/88 transition-[background-color,color] duration-150 hover:bg-white/[0.04] hover:text-foreground disabled:cursor-not-allowed disabled:opacity-50"
    >
      <div className="flex h-5 w-5 shrink-0 items-center justify-center text-primary">
        {icon}
      </div>

      <p className="text-[14px] font-medium text-foreground">{title}</p>
    </button>
  );
}

function WindowAnchorPicker({
  value,
  onChange,
}: {
  value: WindowAnchor | null;
  onChange: (value: WindowAnchor) => void;
}) {
  const { t } = useI18n();
  const selectedLabelKey =
    WINDOW_ANCHOR_OPTIONS.find((option) => option.value === value)?.labelKey ??
    null;

  return (
    <div className="flex items-center gap-4">
      <div
        className="relative h-[100px] w-[148px] shrink-0 rounded-[14px] border border-white/[0.08] bg-white/[0.03] shadow-[inset_0_0_0_1px_rgba(255,255,255,0.02)]"
        role="radiogroup"
        aria-label={t("settings.windowPositionLabel")}
      >
        {WINDOW_ANCHOR_OPTIONS.map((option) => {
          const active = option.value === value;

          return (
            <button
              key={option.value}
              type="button"
              role="radio"
              aria-checked={active}
              aria-label={t(option.labelKey)}
              title={t(option.labelKey)}
              onClick={() => onChange(option.value)}
              className={cn(
                "absolute h-5 w-5 rounded-[8px] transition-colors",
                option.className,
                active
                  ? "bg-primary shadow-[0_0_0_3px_rgba(99,102,241,0.28)]"
                  : "bg-white/[0.08] hover:bg-white/[0.16]",
              )}
            />
          );
        })}
      </div>

      {selectedLabelKey ? (
        <p className="text-[13px] font-medium text-foreground/88">
          {t(selectedLabelKey)}
        </p>
      ) : null}
    </div>
  );
}

function SettingsSelect<T extends string | number>({
  value,
  options,
  onChange,
}: {
  value: T;
  options: Array<{ value: T; label: string }>;
  onChange: (value: T) => void;
}) {
  const [open, setOpen] = useState(false);
  const rootRef = useRef<HTMLDivElement | null>(null);
  const selectedOption =
    options.find((option) => option.value === value) ?? options[0];

  useEffect(() => {
    function handlePointerDown(event: MouseEvent) {
      if (!rootRef.current?.contains(event.target as Node)) {
        setOpen(false);
      }
    }

    function handleEscape(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setOpen(false);
      }
    }

    document.addEventListener("mousedown", handlePointerDown);
    window.addEventListener("keydown", handleEscape);

    return () => {
      document.removeEventListener("mousedown", handlePointerDown);
      window.removeEventListener("keydown", handleEscape);
    };
  }, []);

  return (
    <div ref={rootRef} className="relative">
      <button
        type="button"
        onClick={() => setOpen((current) => !current)}
        className={cn(
          "flex w-full items-center justify-between rounded-[12px] border border-white/[0.06] bg-white/[0.04] px-3 py-2.5 text-left text-[13px] text-foreground shadow-[inset_0_0_0_1px_rgba(255,255,255,0.02)] transition-colors",
          open && "border-primary/50 bg-white/[0.05]",
        )}
        aria-haspopup="listbox"
        aria-expanded={open}
      >
        <span className="truncate font-medium">{selectedOption?.label}</span>
        <ChevronDown
          className={cn(
            "h-4 w-4 shrink-0 text-muted-foreground transition-transform duration-150",
            open && "rotate-180 text-primary",
          )}
        />
      </button>

      {open ? (
        <div className="absolute left-0 right-0 top-[calc(100%+8px)] z-20 overflow-hidden rounded-[12px] border border-white/[0.08] bg-[#10192d] p-1 shadow-[0_18px_40px_rgba(0,0,0,0.45)] backdrop-blur-xl">
          <div className="space-y-0.5" role="listbox">
            {options.map((option) => {
              const active = option.value === value;

              return (
                <button
                  key={String(option.value)}
                  type="button"
                  className={cn(
                    "flex w-full items-center justify-between rounded-[10px] px-3 py-2 text-left text-[13px] transition-colors",
                    active
                      ? "bg-primary/12 text-foreground"
                      : "text-muted-foreground hover:bg-white/[0.04] hover:text-foreground",
                  )}
                  onClick={() => {
                    onChange(option.value);
                    setOpen(false);
                  }}
                  role="option"
                  aria-selected={active}
                >
                  <span className={cn("font-medium", active && "text-primary")}>
                    {option.label}
                  </span>
                  <Check
                    className={cn(
                      "h-4 w-4 transition-opacity",
                      active ? "opacity-100 text-primary" : "opacity-0",
                    )}
                  />
                </button>
              );
            })}
          </div>
        </div>
      ) : null}
    </div>
  );
}

function SettingRow({
  children,
  icon,
  label,
  description,
  trailing,
}: {
  children?: ReactNode;
  icon: ReactNode;
  label: string;
  description?: string;
  trailing?: ReactNode;
}) {
  return (
    <div className="py-5">
      <div className="flex items-start gap-3">
        <div className="mt-0.5 text-primary">{icon}</div>

        <div className="min-w-0 flex-1">
          <div className="flex items-center justify-between gap-3">
            <p className="text-[14px] font-medium text-foreground">{label}</p>
            {trailing}
          </div>
          {description ? (
            <p className="mt-2 text-[12px] leading-5 text-muted-foreground">
              {description}
            </p>
          ) : null}
          {children ? <div className="mt-3">{children}</div> : null}
        </div>
      </div>
    </div>
  );
}
