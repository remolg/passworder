export function isSafeHttpUrl(value: string) {
  const trimmed = value.trim();
  if (!trimmed || /[\s<>]/.test(trimmed)) {
    return false;
  }

  try {
    const url = new URL(trimmed);
    if (url.protocol !== "http:" && url.protocol !== "https:") {
      return false;
    }

    if (url.username || url.password) {
      return false;
    }

    return true;
  } catch {
    return false;
  }
}
