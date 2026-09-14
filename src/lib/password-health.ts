import { VaultEntry } from "@/types/vault";
import { isWeakPassword } from "@/lib/password-strength";

export interface ReusedPasswordGroup {
  password: string;
  entries: VaultEntry[];
}

export interface PasswordHealthReport {
  weakEntries: VaultEntry[];
  reusedGroups: ReusedPasswordGroup[];
}

export function analyzePasswordHealth(entries: VaultEntry[]): PasswordHealthReport {
  const weakEntries = entries.filter((entry) => isWeakPassword(entry.password));
  const byPassword = new Map<string, VaultEntry[]>();

  for (const entry of entries) {
    if (!entry.password) {
      continue;
    }

    const group = byPassword.get(entry.password) ?? [];
    group.push(entry);
    byPassword.set(entry.password, group);
  }

  const reusedGroups = Array.from(byPassword.values())
    .filter((group) => group.length > 1)
    .map((group) => ({
      password: group[0]?.password ?? "",
      entries: group,
    }));

  return { weakEntries, reusedGroups };
}
