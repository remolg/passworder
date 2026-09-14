export function getPasswordStrength(password: string) {
  if (!password) {
    return { segments: 0, labelKey: "strength.empty" as const };
  }

  let score = 0;
  if (password.length >= 8) {
    score += 1;
  }
  if (password.length >= 14) {
    score += 1;
  }
  if (/\p{Lu}/u.test(password) && /\p{Ll}/u.test(password)) {
    score += 1;
  }
  if (/\d/.test(password) || /[^\p{L}\d]/u.test(password)) {
    score += 1;
  }

  if (score >= 4) {
    return { segments: 4, labelKey: "strength.strong" as const };
  }

  if (score === 3) {
    return { segments: 3, labelKey: "strength.medium" as const };
  }

  if (score === 2) {
    return { segments: 2, labelKey: "strength.weak" as const };
  }

  return { segments: 1, labelKey: "strength.veryWeak" as const };
}

export function isWeakPassword(password: string) {
  return Boolean(password) && getPasswordStrength(password).segments <= 2;
}
