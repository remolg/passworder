import { type ReactNode, useEffect, useRef, useState } from "react";
import {
  type LucideIcon,
  Download,
  Folder,
  KeyRound,
  List,
  LockKeyhole,
  Menu,
  HeartPulse,
  Minus,
  Settings2,
  Shield,
  WandSparkles,
  X,
} from "lucide-react";

import { DeleteEntryDialog } from "@/components/delete-entry-dialog";
import { EntryDetailView } from "@/components/entry-detail-view";
import { FoldersPage } from "@/components/folders-page";
import { PasswordGeneratorCard } from "@/components/password-generator-card";
import { PasswordHealthPage } from "@/components/password-health-page";
import { PasswordList } from "@/components/password-list";
import { TrashPage } from "@/components/trash-page";
import { QuickAddForm } from "@/components/quick-add-form";
import { UnlockScreen } from "@/components/unlock-screen";
import { VaultSettingsCard } from "@/components/vault-settings-card";
import { useAutoLock } from "@/hooks/use-auto-lock";
import { useVaultController } from "@/hooks/use-vault-controller";
import {
  appUpdates,
  entryCopyEvents,
  runtimeNotices,
  appWindow,
  vaultApi,
  shortcutRuntime,
  supportsEntryReorder,
  supportsFolderReorder,
  toUpdateErrorKey,
} from "@/lib/desktop";
import {
  getStoredLanguage,
  I18nProvider,
  isTranslationKey,
  persistLanguage,
  type TranslationKey,
  useI18n,
} from "@/lib/i18n";
import { getLogoOption } from "@/lib/logo-catalog";
import { getDefaultGeneratorOptions } from "@/lib/password-generator-preferences";
import { generatePassword } from "@/lib/password-generator";
import { generateTotpCode } from "@/lib/totp";
import { isSafeHttpUrl } from "@/lib/safe-url";
import { cn } from "@/lib/utils";
import {
  AppLanguage,
  EntryCopyFeedback,
  EntryFormValues,
  EntryMutationInput,
  FolderMutationInput,
  PasswordGeneratorOptions,
  ShortcutFormField,
  VaultEntry,
  VaultSettings,
} from "@/types/vault";
import type { AppUpdateInfo, UpdateDownloadState } from "@/types/desktop";

const DEFAULT_QUICK_ADD_VALUES: EntryFormValues = {
  service: "",
  logoId: "",
  folderId: "",
  username: "",
  usernameShortcut: "",
  password: "",
  passwordShortcut: "",
  totpSecret: "",
  totpShortcut: "",
  autotypeShortcut: "",
  url: "",
  notes: "",
  tags: "",
  customLogoDataUrl: "",
  favorite: false,
};

type SectionId =
  | "passwords"
  | "folders"
  | "quick-add"
  | "generator"
  | "health"
  | "settings";

const NAV_ITEMS: Array<{
  id: SectionId;
  labelKey: TranslationKey;
  icon: LucideIcon;
}> = [
  { id: "passwords", labelKey: "nav.passwords", icon: List },
  { id: "folders", labelKey: "nav.folders", icon: Folder },
  { id: "quick-add", labelKey: "nav.quickAdd", icon: KeyRound },
  { id: "generator", labelKey: "nav.generator", icon: WandSparkles },
  { id: "health", labelKey: "nav.health", icon: HeartPulse },
  { id: "settings", labelKey: "nav.settings", icon: Settings2 },
];

export default function App() {
  const controller = useVaultController();
  const [language, setLanguage] = useState<AppLanguage>(() => getStoredLanguage());

  useEffect(() => {
    const payloadLanguage = controller.payload?.settings.language;
    if (payloadLanguage && payloadLanguage !== language) {
      setLanguage(payloadLanguage);
    }
  }, [controller.payload?.settings.language, language]);

  useEffect(() => {
    persistLanguage(language);
    void appWindow.setUiLanguage(language);
  }, [language]);

  return (
    <I18nProvider language={language}>
      <AppContent
        controller={controller}
        language={language}
        onLanguageChange={setLanguage}
      />
    </I18nProvider>
  );
}

function AppContent({
  controller,
  language,
  onLanguageChange,
}: {
  controller: ReturnType<typeof useVaultController>;
  language: AppLanguage;
  onLanguageChange: (language: AppLanguage) => void;
}) {
  const { t, resolveText } = useI18n();
  const [quickAddValues, setQuickAddValues] = useState<EntryFormValues>(
    DEFAULT_QUICK_ADD_VALUES,
  );
  const [searchTerm, setSearchTerm] = useState("");
  const [selectedTag, setSelectedTag] = useState<string | null>(null);
  const [showTrash, setShowTrash] = useState(false);
  const [selectedEntry, setSelectedEntry] = useState<VaultEntry | null>(null);
  const [entryDetailBackSection, setEntryDetailBackSection] =
    useState<SectionId>("passwords");
  const [pendingDeleteEntry, setPendingDeleteEntry] = useState<VaultEntry | null>(null);
  const [activeSection, setActiveSection] = useState<SectionId>("passwords");
  const [quickAddBackSection, setQuickAddBackSection] =
    useState<SectionId>("passwords");
  const [navOpen, setNavOpen] = useState(false);
  const [externalCopyFeedback, setExternalCopyFeedback] =
    useState<EntryCopyFeedback | null>(null);
  const [externalCopyNotice, setExternalCopyNotice] = useState<string | null>(null);
  const [nestedShortcutsSuspended, setNestedShortcutsSuspended] = useState(false);
  const [appShowShortcut, setAppShowShortcut] = useState("");
  const [localStatus, setLocalStatus] = useState<{
    key: string;
    tone: "notice" | "error";
    sequence: number;
  } | null>(null);
  const shortcutsSuspendedRef = useRef(false);

  useEffect(() => {
    function applyWindowLocked(locked: boolean) {
      if (locked) {
        document.documentElement.dataset.windowLocked = "";
        return;
      }

      delete document.documentElement.dataset.windowLocked;
    }

    if (!appWindow.supportsWindowLock()) {
      return;
    }

    let cancelled = false;

    void appWindow.getWindowLocked().then((locked) => {
      if (!cancelled) {
        applyWindowLocked(locked);
      }
    });

    const unsubscribe = appWindow.subscribeWindowLock((locked) => {
      applyWindowLocked(locked);
    });

    return () => {
      cancelled = true;
      unsubscribe();
      delete document.documentElement.dataset.windowLocked;
    };
  }, []);

  useEffect(() => {
    if (!selectedEntry) {
      return;
    }

    const nextSelected =
      controller.payload?.entries.find((entry) => entry.id === selectedEntry.id) ?? null;

    if (!nextSelected) {
      setSelectedEntry(null);
      return;
    }

    if (nextSelected !== selectedEntry) {
      setSelectedEntry(nextSelected);
    }
  }, [controller.payload?.entries, selectedEntry]);

  useEffect(() => {
    if (!controller.notice && !controller.error) {
      return;
    }

    const timeout = window.setTimeout(() => {
      controller.clearMessages();
    }, 4_000);

    return () => {
      window.clearTimeout(timeout);
    };
  }, [controller.notice, controller.error, controller]);

  useEffect(() => {
    return runtimeNotices.subscribe((event) => {
      showLocalStatus(event.key, event.tone === "notice" ? "notice" : "error");
    });
  }, []);

  useEffect(() => {
    let sequence = 0;

    return entryCopyEvents.subscribe((event) => {
      if (shortcutsSuspendedRef.current) {
        return;
      }

      sequence += 1;
      setExternalCopyFeedback(entryCopyEvents.toFeedback(event, sequence));
      setExternalCopyNotice("notice.copiedToClipboard");
    });
  }, []);

  useEffect(() => {
    if (!externalCopyNotice) {
      return;
    }

    const timeout = window.setTimeout(() => {
      setExternalCopyNotice(null);
    }, 1_800);

    return () => {
      window.clearTimeout(timeout);
    };
  }, [externalCopyNotice, externalCopyFeedback?.sequence]);

  useEffect(() => {
    if (!localStatus) {
      return;
    }

    const timeout = window.setTimeout(() => {
      setLocalStatus(null);
    }, 2_400);

    return () => {
      window.clearTimeout(timeout);
    };
  }, [localStatus?.sequence]);

  const autoLock = useAutoLock({
    enabled: Boolean(controller.payload),
    minutes:
      controller.payload?.settings.autoLockMinutes ??
      controller.status.defaultAutoLockMinutes,
    onLock: () => controller.lockVault(false),
  });
  const shortcutsSuspended =
    Boolean(controller.payload) && nestedShortcutsSuspended;

  useEffect(() => {
    if (!appWindow.supportsShowShortcut()) {
      return;
    }

    let cancelled = false;

    void appWindow.getShowShortcut().then((shortcut) => {
      if (!cancelled) {
        setAppShowShortcut(shortcut);
      }
    });

    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    shortcutsSuspendedRef.current = shortcutsSuspended;
    void shortcutRuntime.setSuspended(shortcutsSuspended);

    if (shortcutsSuspended) {
      setExternalCopyFeedback(null);
      setExternalCopyNotice(null);
    }
  }, [shortcutsSuspended]);

  useEffect(() => {
    if (!controller.payload || shortcutsSuspended) {
      return;
    }

    function handleMouseDown(event: MouseEvent) {
      const shortcut = mouseButtonToShortcut(event.button);
      if (!shortcut) {
        return;
      }

      const match = findShortcutEntry(controller.payload?.entries ?? [], shortcut);
      if (!match) {
        return;
      }

      event.preventDefault();
      event.stopPropagation();

      const value =
        match.field === "username"
          ? match.entry.username
          : match.field === "password"
            ? match.entry.password
            : "";

      if (match.field === "autotype") {
        void vaultApi.runAutotype(match.entry.id).catch(() => {});
        return;
      }

      if (match.field === "totp") {
        void generateTotpCode(match.entry.totpSecret)
          .then((result) => handleCopy(result.code))
          .then((success) => {
            if (!success) {
              return;
            }

            const sequence = Date.now();
            setExternalCopyFeedback({
              entryId: match.entry.id,
              field: "totp",
              sequence,
            });
            setExternalCopyNotice("notice.copiedToClipboard");
          })
          .catch(() => {});
        return;
      }

      if (!value) {
        return;
      }

      void handleCopy(value).then((success) => {
        if (!success) {
          return;
        }

        const sequence = Date.now();
        setExternalCopyFeedback({
          entryId: match.entry.id,
          field: match.field,
          sequence,
        });
        setExternalCopyNotice("notice.copiedToClipboard");
      });
    }

    window.addEventListener("mousedown", handleMouseDown, true);
    return () => {
      window.removeEventListener("mousedown", handleMouseDown, true);
    };
  }, [controller.payload, shortcutsSuspended]);

  const statusMessageKey =
    controller.error ?? localStatus?.key ?? externalCopyNotice ?? controller.notice;
  const statusMessage = statusMessageKey
    ? resolveText(statusMessageKey, controller.noticeValues)
    : undefined;
  const statusTone: "notice" | "error" = controller.error
    ? "error"
    : localStatus?.tone ?? "notice";
  const availableTags = controller.payload
    ? collectAvailableTags(controller.payload.entries, language)
    : [];
  const folderNameById = new Map<string, string>(
    controller.payload?.folders.map((folder) => [folder.id, folder.name]) ?? [],
  );

  useEffect(() => {
    if (!selectedTag) {
      return;
    }

    const normalizedSelectedTag = normalizeFilterValue(selectedTag, language);
    const tagStillExists = availableTags.some(
      (tag) => normalizeFilterValue(tag, language) === normalizedSelectedTag,
    );

    if (!tagStillExists) {
      setSelectedTag(null);
    }
  }, [availableTags, language, selectedTag]);

  useEffect(() => {
    setNestedShortcutsSuspended(false);
  }, [activeSection, selectedEntry?.id]);

  useEffect(() => {
    if (controller.payload) {
      return;
    }

    setShowTrash(false);
    setSelectedEntry(null);
    setPendingDeleteEntry(null);
    setQuickAddValues(DEFAULT_QUICK_ADD_VALUES);
    setExternalCopyFeedback(null);
    setExternalCopyNotice(null);
    setNestedShortcutsSuspended(false);
  }, [controller.payload]);

  if (controller.loading) {
    return (
      <WindowShell
        footer={
          <StatusBar
            locked
            defaultAutoLockMinutes={controller.status.defaultAutoLockMinutes}
            message={statusMessage}
            tone={statusTone}
          />
        }
      >
        <div className="flex flex-1 items-center justify-center px-8">
          <div className="w-full max-w-[250px] text-center">
            <div className="mx-auto flex h-14 w-14 items-center justify-center rounded-full bg-white/[0.04] text-primary">
              <Shield className="h-6 w-6" />
            </div>
            <p className="mt-5 text-sm font-semibold text-foreground">
              {t("loading.title")}
            </p>
            <p className="mt-2 text-xs leading-6 text-muted-foreground">
              {t("loading.description")}
            </p>
          </div>
        </div>
      </WindowShell>
    );
  }

  if (!controller.status.vaultExists || !controller.payload) {
    return (
      <WindowShell
        footer={
          <StatusBar
            locked
            defaultAutoLockMinutes={controller.status.defaultAutoLockMinutes}
            message={statusMessage}
            tone={statusTone}
          />
        }
      >
        <UnlockScreen
          hasVault={controller.status.vaultExists}
          busy={controller.busy}
          error={controller.error}
          runtimeMissing={controller.runtimeMissing}
          storagePath={controller.status.storagePath}
          onCreateVault={controller.initializeVault}
          onUnlockVault={controller.unlockVault}
        />
      </WindowShell>
    );
  }

  const filteredEntries = sortFavoritesFirst(
    controller.payload.entries.filter((entry) =>
      matchesFilters(entry, searchTerm, selectedTag, language, folderNameById),
    ),
  );

  function showLocalStatus(key: string, tone: "notice" | "error" = "notice") {
    setLocalStatus({
      key,
      tone,
      sequence: Date.now(),
    });
  }

  function isShortcutAvailable(
    entryId: string | undefined,
    shortcut: string,
    field: ShortcutFormField,
  ) {
    if (shortcut && shortcut === appShowShortcut) {
      return false;
    }

    return !controller.payload?.entries.some((entry) => {
      const sameEntryField =
        (field === "usernameShortcut" && entry.id === entryId) ||
        (field === "passwordShortcut" && entry.id === entryId) ||
        (field === "totpShortcut" && entry.id === entryId) ||
        (field === "autotypeShortcut" && entry.id === entryId);

      if (sameEntryField) {
        return false;
      }

      return (
        entry.usernameShortcut === shortcut ||
        entry.passwordShortcut === shortcut ||
        entry.totpShortcut === shortcut ||
        entry.autotypeShortcut === shortcut
      );
    });
  }

  function handleShortcutRejected(messageKey: string) {
    showLocalStatus(messageKey, "error");
  }

  function handleOpenUrl(url: string) {
    if (!isSafeHttpUrl(url)) {
      showLocalStatus("errors.urlUnsafe", "error");
      return;
    }

    void appWindow.openExternal(url.trim());
  }

  async function handleQuickAddSubmit() {
    const success = await controller.saveEntry(toMutationInput(quickAddValues));
    if (!success) {
      return;
    }

    autoLock.touch();
    setQuickAddValues(DEFAULT_QUICK_ADD_VALUES);
    setActiveSection("passwords");
  }

  function handleTagSelect(tag: string) {
    const normalizedTag = normalizeFilterValue(tag, language);
    if (!normalizedTag) {
      return;
    }

    const canonicalTag =
      availableTags.find(
        (candidate) => normalizeFilterValue(candidate, language) === normalizedTag,
      ) ?? tag.trim();

    setSelectedTag((current) =>
      normalizeFilterValue(current ?? "", language) === normalizedTag ? null : canonicalTag,
    );
    setActiveSection("passwords");
    setSelectedEntry(null);
  }

  function handleClearFilters() {
    setSearchTerm("");
    setSelectedTag(null);
  }

  function handleDeleteRequest(entry: VaultEntry) {
    setPendingDeleteEntry(entry);
  }

  async function handleDeleteConfirm(entry: VaultEntry) {
    setPendingDeleteEntry(null);
    setActiveSection(entryDetailBackSection);
    setSelectedEntry((current) => (current?.id === entry.id ? null : current));

    const success = await controller.deleteEntry(entry.id);
    if (!success) {
      return;
    }

    autoLock.touch();
  }

  async function handleCreateFolder(input: FolderMutationInput) {
    const success = await controller.createFolder(input);
    if (success) {
      autoLock.touch();
    }

    return success;
  }

  async function handleUpdateFolder(input: { id: string; name: string; logoId?: string }) {
    const success = await controller.updateFolder(input);
    if (success) {
      autoLock.touch();
    }

    return success;
  }

  async function handleDeleteFolder(id: string) {
    const success = await controller.deleteFolder(id);
    if (success) {
      autoLock.touch();
    }

    return success;
  }

  function handleCreateEntryInFolder(folderId: string) {
    setQuickAddValues({
      ...DEFAULT_QUICK_ADD_VALUES,
      folderId,
    });
    setSelectedEntry(null);
    setQuickAddBackSection("folders");
    setActiveSection("quick-add");
  }

  function handleOpenFolderEntry(entry: VaultEntry) {
    setExternalCopyFeedback(null);
    setExternalCopyNotice(null);
    setEntryDetailBackSection("folders");
    setSelectedEntry(entry);
    setActiveSection("passwords");
  }

  function handleOpenPasswordEntry(entry: VaultEntry) {
    setExternalCopyFeedback(null);
    setExternalCopyNotice(null);
    setEntryDetailBackSection("passwords");
    setSelectedEntry(entry);
  }

  async function handleToggleFavorite(entry: VaultEntry, favorite: boolean) {
    const success = await controller.saveEntry(
      toMutationInputFromEntry(entry, { favorite }),
      { quiet: true },
    );
    if (success) {
      autoLock.touch();
    }
  }

  async function handleSaveEdit(values: EntryFormValues) {
    const success = await controller.saveEntry(toMutationInput(values));
    if (!success) {
      return;
    }

    autoLock.touch();
    setActiveSection(entryDetailBackSection);
    setSelectedEntry(null);
  }

  async function handleReorder(entryIds: string[]) {
    const success = await controller.reorderEntries(entryIds);
    if (success) {
      autoLock.touch();
    }
  }

  async function handlePasswordListReorder(entryIds: string[]) {
    const stored = controller.payload?.entries ?? [];
    await handleReorder(applyFavoriteGroupedReorder(stored, entryIds));
  }

  async function handleReorderFolders(folderIds: string[]) {
    const success = await controller.reorderFolders(folderIds);
    if (success) {
      autoLock.touch();
    }
  }

  async function handleReorderFolderEntries(folderId: string, folderEntryIds: string[]) {
    const payload = controller.payload;
    if (!payload) {
      return;
    }

    const folderEntryIdSet = new Set(folderEntryIds);
    const currentFolderEntries = payload.entries.filter(
      (entry) => entry.folderId === folderId,
    );

    if (
      folderEntryIds.length !== currentFolderEntries.length ||
      folderEntryIdSet.size !== folderEntryIds.length ||
      currentFolderEntries.some((entry) => !folderEntryIdSet.has(entry.id))
    ) {
      return;
    }

    const nextFolderEntryIds = folderEntryIds.slice();
    const nextEntryIds = payload.entries.map((entry) => {
      if (entry.folderId !== folderId) {
        return entry.id;
      }

      return nextFolderEntryIds.shift() ?? entry.id;
    });

    await handleReorder(nextEntryIds);
  }

  async function handleSettingsChange(nextSettings: VaultSettings) {
    const previousLanguage = language;

    if (nextSettings.language !== language) {
      onLanguageChange(nextSettings.language);
    }

    const success = await controller.updateSettings(nextSettings);
    if (!success && nextSettings.language !== previousLanguage) {
      onLanguageChange(previousLanguage);
      return;
    }

    autoLock.touch();
  }

  async function handleMasterPasswordChange(
    currentPassword: string,
    nextPassword: string,
  ) {
    const success = await controller.changeMasterPassword({
      currentPassword,
      nextPassword,
    });

    if (success) {
      autoLock.touch();
    }

    return success;
  }

  function applyGeneratedPassword(password: string) {
    setQuickAddValues((current) => ({
      ...current,
      password,
    }));
    setQuickAddBackSection("generator");
    setActiveSection("quick-add");
  }

  function generateInlinePassword() {
    const password = generatePassword(defaultGeneratorOptions());
    applyGeneratedPassword(password);
  }

  async function handleCopy(value: string) {
    if (!value) {
      return false;
    }

    const success = await controller.copyToClipboard(value);
    if (success) {
      autoLock.touch();
    }

    return success;
  }

  async function handleManualLock() {
    await controller.lockVault(true);
    setActiveSection("passwords");
    setSelectedEntry(null);
  }

  return (
    <>
      <WindowShell
        leftSlot={
          <button
            type="button"
            onClick={() => setNavOpen((current) => !current)}
            className="titlebar-no-drag flex h-7 w-7 items-center justify-center rounded-[10px] text-muted-foreground transition-colors hover:bg-white/[0.04] hover:text-foreground"
            aria-label={t("window.openMenu")}
          >
            <Menu className="h-4 w-4" />
          </button>
        }
        topSlot={
          <button
            type="button"
            onClick={() => void handleManualLock()}
            className="titlebar-no-drag flex h-7 w-7 items-center justify-center rounded-[10px] text-muted-foreground transition-colors hover:bg-white/[0.04] hover:text-foreground"
            aria-label={t("window.lockVault")}
          >
            <LockKeyhole className="h-4 w-4" />
          </button>
        }
        footer={
          <StatusBar
            entryCount={controller.payload.entries.length}
            settings={controller.payload.settings}
            message={statusMessage}
            tone={statusTone}
          />
        }
      >
        <div className="flex min-h-0 flex-1 overflow-hidden">
          <div className="relative min-h-0 flex-1 overflow-hidden">
            {navOpen ? (
              <button
                type="button"
                aria-label={t("window.closeMenu")}
                className="absolute inset-0 z-20 bg-slate-950/24"
                onClick={() => setNavOpen(false)}
              />
            ) : null}

            <aside
              className={cn(
                "absolute inset-y-0 left-0 z-30 flex w-[84px] flex-col bg-[#0c1528]/92 px-2 py-3 backdrop-blur-md transition-transform duration-150",
                navOpen ? "translate-x-0" : "-translate-x-full",
              )}
            >
              <div className="space-y-1">
                {NAV_ITEMS.map(({ id, labelKey, icon: Icon }) => {
                  const active = activeSection === id;

                  return (
                    <button
                      key={id}
                      type="button"
                      onClick={() => {
                        if (id === "quick-add") {
                          setQuickAddBackSection(
                            activeSection === "quick-add" ? "passwords" : activeSection,
                          );
                        }
                        setShowTrash(false);
                        setActiveSection(id);
                      }}
                      className={cn(
                        "group relative flex w-full flex-col items-center justify-center gap-2 rounded-[12px] px-2 py-3 text-center transition-colors",
                        active
                          ? "text-primary"
                          : "text-muted-foreground hover:bg-white/[0.03] hover:text-foreground",
                      )}
                    >
                      {active ? (
                        <span className="absolute inset-y-2 left-0 w-[2px] rounded-full bg-primary" />
                      ) : null}
                      <Icon className="h-4 w-4" />
                      <span className="mono-label text-[8px] tracking-[0.14em]">
                        {t(labelKey)}
                      </span>
                    </button>
                  );
                })}
              </div>

            </aside>

            <div className="h-full min-h-0 overflow-hidden">
              {showTrash ? (
                <TrashPage
                  items={controller.payload.trash ?? []}
                  busy={controller.busy}
                  onBack={() => setShowTrash(false)}
                  onRestore={(entry) => {
                    void controller.restoreEntry(entry.id).then((success) => {
                      if (success) {
                        autoLock.touch();
                      }
                    });
                  }}
                  onPurge={(entry) => {
                    void controller.purgeTrashEntry(entry.id).then((success) => {
                      if (success) {
                        autoLock.touch();
                      }
                    });
                  }}
                  onEmpty={() => {
                    void controller.emptyTrash().then((success) => {
                      if (success) {
                        autoLock.touch();
                      }
                    });
                  }}
                />
              ) : null}

              {activeSection === "passwords" && !showTrash ? (
                <div className="relative h-full min-h-0 overflow-hidden">
                  <div className={cn("h-full min-h-0", selectedEntry && "hidden")}>
                    <PasswordList
                      entries={filteredEntries}
                      totalEntries={controller.payload.entries.length}
                      availableTags={availableTags}
                      folderNameById={folderNameById}
                      selectedTag={selectedTag}
                      searchTerm={searchTerm}
                      onSearchChange={setSearchTerm}
                      onTagSelect={handleTagSelect}
                      onClearFilters={handleClearFilters}
                      onOpenDetails={handleOpenPasswordEntry}
                      dragEnabled={supportsEntryReorder()}
                      externalCopyFeedback={externalCopyFeedback}
                      filterActive={Boolean(searchTerm.trim()) || Boolean(selectedTag)}
                      onReorder={handlePasswordListReorder}
                      onCopyUsername={(entry) => handleCopy(entry.username)}
                      onCopyPassword={(entry) => handleCopy(entry.password)}
                      onCopyTotp={handleCopy}
                      visible={!selectedEntry}
                      onCreateNew={() => {
                        setSelectedEntry(null);
                        setQuickAddBackSection("passwords");
                        setActiveSection("quick-add");
                      }}
                    />
                  </div>
                  {selectedEntry ? (
                    <div className="absolute inset-0 min-h-0 overflow-hidden">
                      <EntryDetailView
                        entry={selectedEntry}
                        folders={controller.payload.folders}
                        busy={controller.busy}
                        onBack={() => {
                          setSelectedEntry(null);
                          setActiveSection(entryDetailBackSection);
                        }}
                        onCopyPassword={handleCopy}
                        onOpenUrl={handleOpenUrl}
                        isShortcutAvailable={(shortcut, field) =>
                          isShortcutAvailable(selectedEntry.id, shortcut, field)
                        }
                        onShortcutRejected={handleShortcutRejected}
                        onShortcutSuspendChange={setNestedShortcutsSuspended}
                        onDelete={handleDeleteRequest}
                        onSave={handleSaveEdit}
                        onToggleFavorite={(favorite) =>
                          void handleToggleFavorite(selectedEntry, favorite)
                        }
                      />
                    </div>
                  ) : null}
                </div>
              ) : null}

              {activeSection === "folders" && !showTrash ? (
                <FoldersPage
                  folders={controller.payload.folders}
                  entries={controller.payload.entries}
                  busy={controller.busy}
                  dragEnabled={supportsEntryReorder()}
                  folderDragEnabled={supportsFolderReorder()}
                  externalCopyFeedback={externalCopyFeedback}
                  onShortcutSuspendChange={setNestedShortcutsSuspended}
                  onCreateFolder={handleCreateFolder}
                  onUpdateFolder={handleUpdateFolder}
                  onDeleteFolder={handleDeleteFolder}
                  onOpenEntry={handleOpenFolderEntry}
                  onCreateEntryInFolder={handleCreateEntryInFolder}
                  onReorderFolders={handleReorderFolders}
                  onReorderFolderEntries={handleReorderFolderEntries}
                  onCopyUsername={(entry) => handleCopy(entry.username)}
                  onCopyPassword={(entry) => handleCopy(entry.password)}
                />
              ) : null}

              {activeSection === "quick-add" && !showTrash ? (
                <QuickAddForm
                  values={quickAddValues}
                  folders={controller.payload.folders}
                  busy={controller.busy}
                  onBack={() => setActiveSection(quickAddBackSection)}
                  onChange={(field, value) =>
                    setQuickAddValues((current) => ({
                      ...current,
                      [field]: value,
                    }))
                  }
                  onCopyPassword={handleCopy}
                  onOpenUrl={handleOpenUrl}
                  isShortcutAvailable={(shortcut, field) =>
                    isShortcutAvailable(quickAddValues.id, shortcut, field)
                  }
                  onShortcutRejected={handleShortcutRejected}
                  onShortcutSuspendChange={setNestedShortcutsSuspended}
                  onGeneratePassword={generateInlinePassword}
                  onSubmit={handleQuickAddSubmit}
                />
              ) : null}

              {activeSection === "generator" && !showTrash ? (
                <PasswordGeneratorCard
                  onApply={applyGeneratedPassword}
                  onCopy={handleCopy}
                />
              ) : null}

              {activeSection === "health" && !showTrash ? (
                <PasswordHealthPage
                  entries={controller.payload.entries}
                  onOpenEntry={(entry) => {
                    setEntryDetailBackSection("health");
                    setSelectedEntry(entry);
                    setActiveSection("passwords");
                  }}
                />
              ) : null}

              {activeSection === "settings" && !showTrash ? (
                <VaultSettingsCard
                  busy={controller.busy}
                  settings={controller.payload.settings}
                  trashCount={(controller.payload.trash ?? []).length}
                  onOpenTrash={() => {
                    setSelectedEntry(null);
                    setShowTrash(true);
                  }}
                  storagePath={controller.status.storagePath}
                  usedShortcuts={controller.payload.entries.flatMap((entry) =>
                    [
                      entry.usernameShortcut,
                      entry.passwordShortcut,
                      entry.totpShortcut,
                      entry.autotypeShortcut,
                    ].filter(Boolean),
                  )}
                  onExport={controller.exportEntries}
                  onImport={controller.importEntries}
                  onImportExternal={controller.importExternalEntries}
                  onChange={handleSettingsChange}
                  onChangeMasterPassword={handleMasterPasswordChange}
                  onShowShortcutChange={setAppShowShortcut}
                  onShortcutSuspendChange={setNestedShortcutsSuspended}
                />
              ) : null}
            </div>
          </div>
        </div>
      </WindowShell>
      <DeleteEntryDialog
        entry={pendingDeleteEntry}
        open={Boolean(pendingDeleteEntry)}
        busy={controller.busy}
        onClose={() => setPendingDeleteEntry(null)}
        onConfirm={handleDeleteConfirm}
      />
    </>
  );
}

function toMutationInput(values: EntryFormValues): EntryMutationInput {
  return {
    id: values.id,
    service: values.service.trim(),
    logoId: values.logoId.trim() || undefined,
    folderId: values.folderId.trim() || undefined,
    username: values.username.trim(),
    usernameShortcut: values.usernameShortcut,
    password: values.password,
    passwordShortcut: values.passwordShortcut,
    totpSecret: values.totpSecret,
    totpShortcut: values.totpShortcut,
    autotypeShortcut: values.autotypeShortcut,
    url: values.url.trim(),
    notes: values.notes.trim(),
    tags: values.tags
      .split(",")
      .map((tag) => tag.trim())
      .filter(Boolean),
    customLogoDataUrl: values.customLogoDataUrl.trim() || undefined,
    favorite: values.favorite,
  };
}

function toMutationInputFromEntry(
  entry: VaultEntry,
  patch?: Partial<EntryMutationInput>,
): EntryMutationInput {
  return {
    id: entry.id,
    service: entry.service,
    logoId: entry.logoId,
    folderId: entry.folderId,
    username: entry.username,
    usernameShortcut: entry.usernameShortcut,
    password: entry.password,
    passwordShortcut: entry.passwordShortcut,
    totpSecret: entry.totpSecret,
    totpShortcut: entry.totpShortcut,
    autotypeShortcut: entry.autotypeShortcut,
    url: entry.url,
    notes: entry.notes,
    tags: entry.tags,
    customLogoDataUrl: entry.customLogoDataUrl,
    favorite: Boolean(entry.favorite),
    ...patch,
  };
}

function applyFavoriteGroupedReorder(storedEntries: VaultEntry[], displayIds: string[]) {
  const storedIds = storedEntries.map((entry) => entry.id);
  if (
    storedIds.length !== displayIds.length ||
    storedIds.some((id) => !displayIds.includes(id))
  ) {
    return displayIds;
  }

  const entryById = new Map(storedEntries.map((entry) => [entry.id, entry]));
  const favoriteIds = displayIds.filter((id) => entryById.get(id)?.favorite);
  const restIds = displayIds.filter((id) => !entryById.get(id)?.favorite);
  let favoriteIndex = 0;
  let restIndex = 0;

  return storedIds.map((id) => {
    if (entryById.get(id)?.favorite) {
      return favoriteIds[favoriteIndex++] ?? id;
    }

    return restIds[restIndex++] ?? id;
  });
}

function sortFavoritesFirst(entries: VaultEntry[]) {
  const favorites = entries.filter((entry) => entry.favorite);
  const rest = entries.filter((entry) => !entry.favorite);
  return [...favorites, ...rest];
}

function matchesFilters(
  entry: VaultEntry,
  searchTerm: string,
  selectedTag: string | null,
  language: AppLanguage,
  folderNameById: Map<string, string>,
) {
  if (!matchesSearch(entry, searchTerm, language, folderNameById)) {
    return false;
  }

  if (!selectedTag) {
    return true;
  }

  const normalizedSelectedTag = normalizeFilterValue(selectedTag, language);
  return entry.tags.some(
    (tag) => normalizeFilterValue(tag, language) === normalizedSelectedTag,
  );
}

function matchesSearch(
  entry: VaultEntry,
  searchTerm: string,
  language: AppLanguage,
  folderNameById: Map<string, string>,
) {
  const query = normalizeFilterValue(searchTerm, language);
  if (!query) {
    return true;
  }

  const logo = getLogoOption(entry.logoId);
  const folderName = entry.folderId ? folderNameById.get(entry.folderId) ?? "" : "";
  const haystack = [
    entry.service,
    logo?.label ?? "",
    logo?.tag ?? "",
    folderName,
    entry.username,
    entry.url,
    entry.notes,
    ...entry.tags,
  ]
    .join(" ")
    .trim();

  return normalizeFilterValue(haystack, language).includes(query);
}

function collectAvailableTags(entries: VaultEntry[], language: AppLanguage) {
  const locale = language === "tr" ? "tr-TR" : "en-US";
  const uniqueTags = new Map<string, string>();

  for (const entry of entries) {
    for (const tag of entry.tags) {
      const trimmedTag = tag.trim();
      const normalizedTag = normalizeFilterValue(trimmedTag, language);

      if (!trimmedTag || uniqueTags.has(normalizedTag)) {
        continue;
      }

      uniqueTags.set(normalizedTag, trimmedTag);
    }
  }

  return Array.from(uniqueTags.values()).sort((left, right) =>
    left.localeCompare(right, locale),
  );
}

function normalizeFilterValue(value: string, language: AppLanguage) {
  const locale = language === "tr" ? "tr-TR" : "en-US";
  return value.trim().toLocaleLowerCase(locale);
}

function mouseButtonToShortcut(button: number) {
  if (button === 1) {
    return "MouseMiddle";
  }

  if (button === 3) {
    return "MouseBack";
  }

  if (button === 4) {
    return "MouseForward";
  }

  return "";
}

function findShortcutEntry(entries: VaultEntry[], shortcut: string) {
  for (const entry of entries) {
    if (entry.usernameShortcut === shortcut) {
      return {
        entry,
        field: "username" as const,
      };
    }

    if (entry.passwordShortcut === shortcut) {
      return {
        entry,
        field: "password" as const,
      };
    }

    if (entry.totpShortcut === shortcut) {
      return {
        entry,
        field: "totp" as const,
      };
    }

    if (entry.autotypeShortcut === shortcut) {
      return {
        entry,
        field: "autotype" as const,
      };
    }
  }

  return null;
}

function defaultGeneratorOptions(): PasswordGeneratorOptions {
  return getDefaultGeneratorOptions();
}

function WindowShell({
  children,
  footer,
  leftSlot,
  topSlot,
}: {
  children: ReactNode;
  footer?: ReactNode;
  leftSlot?: ReactNode;
  topSlot?: ReactNode;
}) {
  const { t } = useI18n();

  return (
    <main className="relative flex h-screen w-screen flex-col overflow-hidden border border-white/[0.05] bg-[#11182a] text-foreground">
      <div className="pointer-events-none absolute inset-0 bg-[linear-gradient(180deg,#18213c_0%,#161f38_24%,#141d34_48%,#121a2f_72%,#101827_100%)]" />
      <div className="pointer-events-none absolute inset-0 bg-[radial-gradient(circle_at_0%_0%,rgba(99,102,241,0.10),rgba(99,102,241,0.045)_34%,transparent_72%)]" />

      <header className="titlebar-drag relative z-10 flex h-10 items-center justify-between border-b border-white/[0.05] bg-[#0f172a]/88 px-3 backdrop-blur-md">
        <div className="flex min-w-0 items-center gap-3">
          {leftSlot}
          <div className="titlebar-no-drag flex h-9 w-9 items-center justify-center rounded-full bg-white/[0.03] text-primary">
            <Shield className="h-4 w-4" />
          </div>
          <div className="min-w-0">
            <p className="mono-label truncate text-[10px] font-black text-primary">
              Passworder
            </p>
          </div>
        </div>

        <div className="flex items-center gap-1">
          {topSlot}
          <WindowControlButton
            label={t("window.minimize")}
            onClick={() => void appWindow.minimize()}
          >
            <Minus className="h-4 w-4" />
          </WindowControlButton>
          <WindowControlButton
            label={t("window.close")}
            onClick={() => void appWindow.close()}
          >
            <X className="h-4 w-4" />
          </WindowControlButton>
        </div>
      </header>

      <div className="relative z-10 flex min-h-0 flex-1 flex-col overflow-hidden">
        {children}
      </div>
      <div className="relative z-20 shrink-0">{footer}</div>
    </main>
  );
}

function WindowControlButton({
  children,
  label,
  onClick,
}: {
  children: ReactNode;
  label: string;
  onClick: () => void;
}) {
  return (
    <button
      type="button"
      onClick={onClick}
      className="titlebar-no-drag flex h-7 w-7 items-center justify-center rounded-[10px] text-muted-foreground transition-colors hover:bg-white/[0.04] hover:text-foreground"
      aria-label={label}
    >
      {children}
    </button>
  );
}

function StatusBar({
  defaultAutoLockMinutes,
  entryCount,
  locked,
  message,
  settings,
  tone = "notice",
}: {
  defaultAutoLockMinutes?: number;
  entryCount?: number;
  locked?: boolean;
  message?: string;
  settings?: VaultSettings;
  tone?: "notice" | "error";
}) {
  const { t, resolveText } = useI18n();
  const [updateInfo, setUpdateInfo] = useState<AppUpdateInfo | null>(null);
  const [updateDownloadState, setUpdateDownloadState] =
    useState<UpdateDownloadState | null>(null);

  useEffect(() => {
    let cancelled = false;

    void appUpdates
      .getInfo()
      .then((info) => {
        if (!cancelled) {
          setUpdateInfo(info?.updateAvailable ? info : null);
        }
      })
      .catch(() => {
        if (!cancelled) {
          setUpdateInfo(null);
        }
      });

    return () => {
      cancelled = true;
    };
  }, []);

  useEffect(() => {
    let cancelled = false;

    void appUpdates
      .getDownloadState()
      .then((state) => {
        if (!cancelled && state && state.status !== "idle") {
          setUpdateDownloadState(state);
        }
      })
      .catch(() => {});

    const unsubscribe = appUpdates.subscribeDownload((state) => {
      if (!cancelled) {
        setUpdateDownloadState(state);
      }
    });

    return () => {
      cancelled = true;
      unsubscribe();
    };
  }, []);

  const hasUpdate = Boolean(updateInfo?.updateAvailable);
  const hasDownload = Boolean(updateInfo?.downloadUrl);
  const updateDownloadStatus = updateDownloadState?.status ?? "idle";
  const updateDownloading = updateDownloadStatus === "downloading";
  const updateReady = updateDownloadStatus === "ready";
  const updateInstalling = updateDownloadStatus === "installing";
  const updateDownloadFailed = updateDownloadStatus === "error";
  const updateActionBusy = updateDownloading || updateInstalling;
  const updateProgress = Math.max(0, Math.min(100, updateDownloadState?.progress ?? 0));
  const footerActionUrl = hasUpdate
    ? updateInfo?.downloadUrl ??
      updateInfo?.releaseUrl ??
      "https://github.com/remolg/passworder/releases/latest"
    : "https://gitgit.me/remolg";
  const footerActionLabel = hasUpdate
    ? updateInstalling
      ? t("status.installingUpdate")
      : updateDownloading
        ? t("status.downloadingUpdate", { progress: updateProgress })
        : updateReady
          ? t("status.installUpdate")
          : updateDownloadFailed
            ? t("status.updateDownloadFailed")
            : hasDownload
              ? t("status.downloadUpdate")
              : t("status.updateAvailable")
    : "made by remolg";
  const footerActionTitle = hasUpdate
    ? updateInfo?.latestVersion
      ? `${
          hasDownload
            ? t("status.downloadUpdateTitle")
            : t("status.updateAvailableTitle")
        } (${updateInfo.latestVersion}${
          updateInfo.downloadName ? `, ${updateInfo.downloadName}` : ""
        })`
      : hasDownload
        ? t("status.downloadUpdateTitle")
        : t("status.updateAvailableTitle")
    : "made by remolg";

  async function handleFooterAction() {
    if (!hasUpdate) {
      await appWindow.openExternal(footerActionUrl);
      return;
    }

    if (updateActionBusy) {
      return;
    }

    try {
      if (updateReady) {
        const state = await appUpdates.install();
        setUpdateDownloadState(state);
        return;
      }

      if (hasDownload) {
        const state = await appUpdates.download();
        setUpdateDownloadState(state);
        return;
      }
    } catch (caughtError) {
      setUpdateDownloadState({
        status: "error",
        progress: 0,
        error: toUpdateErrorKey(caughtError),
      });
      await appWindow.openExternal(footerActionUrl);
      return;
    }

    await appWindow.openExternal(footerActionUrl);
  }

  return (
    <footer className="relative z-10 flex h-9 items-center justify-between border-t border-white/[0.06] bg-[#11182a]/94 px-3 text-[10px] uppercase tracking-[0.14em] text-[#aeb7d8]">
      <div className="flex min-w-0 items-center gap-2 truncate">
        <span className="h-2 w-2 rounded-full bg-primary shadow-[0_0_10px_rgba(99,102,241,0.55)]" />
        <span className="truncate">
          {locked
            ? t("status.lockedVault")
            : t("common.itemsCount", { count: entryCount ?? 0 })}
        </span>
      </div>

      <div className="flex min-w-0 flex-1 items-center justify-end pl-3">
        <div className="relative flex h-7 w-full min-w-[170px] items-center justify-end overflow-hidden">
          <button
            type="button"
            onClick={() => void handleFooterAction()}
            aria-label={footerActionTitle}
            title={footerActionTitle}
            disabled={updateActionBusy}
            className={cn(
              "titlebar-no-drag relative inline-flex h-7 max-w-full items-center justify-end gap-1.5 whitespace-nowrap text-[11px] font-medium leading-[1.2] normal-case tracking-[0.04em] transition-all duration-500 ease-[cubic-bezier(0.22,1,0.36,1)] motion-reduce:transition-none",
              hasUpdate
                ? "rounded-[8px] bg-primary/15 px-2 text-primary hover:bg-primary/20 hover:text-[#dfe2ff]"
                : "px-0 text-[#9fa7ff] hover:text-[#c0c1ff]",
              updateActionBusy && "cursor-default opacity-85",
              message
                ? "pointer-events-none -translate-y-2 opacity-0"
                : "translate-y-0 opacity-100",
            )}
            style={{ fontFamily: '"Space Grotesk", Inter, "Segoe UI", sans-serif' }}
          >
            {hasUpdate ? <Download className="h-3 w-3 shrink-0" /> : null}
            <span className="truncate">
              {updateDownloadFailed
                ? resolveText(
                    isTranslationKey(updateDownloadState?.error ?? "")
                      ? updateDownloadState?.error
                      : "errors.updateDownloadFailed",
                  )
                : footerActionLabel}
            </span>
          </button>

          <span
            aria-live={tone === "error" ? "assertive" : "polite"}
            className={cn(
              "absolute right-0 top-0 flex h-7 max-w-full items-center justify-end text-right text-[11px] font-medium leading-[1.2] normal-case tracking-[0.04em] transition-all duration-500 ease-[cubic-bezier(0.22,1,0.36,1)] motion-reduce:transition-none",
              tone === "error" ? "text-destructive" : "text-[#9fa7ff]",
              message
                ? "translate-y-0 opacity-100"
                : "pointer-events-none translate-y-3 opacity-0",
            )}
            style={{ fontFamily: '"Space Grotesk", Inter, "Segoe UI", sans-serif' }}
            title={message}
          >
            <span className="max-w-full truncate">{message}</span>
          </span>
        </div>
      </div>
    </footer>
  );
}
