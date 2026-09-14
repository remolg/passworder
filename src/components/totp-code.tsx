import { useEffect, useState } from "react";
import { Check, Copy } from "lucide-react";

import { useCopyFeedback } from "@/hooks/use-copy-feedback";
import { useI18n } from "@/lib/i18n";
import { generateTotpCode, parseTotpInput } from "@/lib/totp";
import { cn } from "@/lib/utils";

interface TotpCodeProps {
  secret: string;
  onCopy?: (code: string) => Promise<boolean>;
  compact?: boolean;
}

export function TotpCode({ secret, onCopy, compact = false }: TotpCodeProps) {
  const { t } = useI18n();
  const copyFeedback = useCopyFeedback();
  const copied = copyFeedback.isCopied("totp");
  const [code, setCode] = useState("");
  const [remaining, setRemaining] = useState(30);

  useEffect(() => {
    let cancelled = false;

    async function tick() {
      try {
        const parsed = parseTotpInput(secret);
        if (!parsed.secret) {
          if (!cancelled) {
            setCode("");
            setRemaining(30);
          }
          return;
        }

        const next = await generateTotpCode(parsed.secret);
        if (!cancelled) {
          setCode(next.code);
          setRemaining(next.remainingSeconds);
        }
      } catch {
        if (!cancelled) {
          setCode("");
        }
      }
    }

    void tick();
    const interval = window.setInterval(() => {
      void tick();
    }, 1000);

    return () => {
      cancelled = true;
      window.clearInterval(interval);
    };
  }, [secret]);

  if (!code) {
    return null;
  }

  const grouped = `${code.slice(0, 3)} ${code.slice(3)}`;
  const progress = remaining / 30;

  async function handleCopy() {
    if (!onCopy || !code) {
      return;
    }

    const success = await onCopy(code);
    if (success) {
      copyFeedback.markCopied("totp");
    }
  }

  return (
    <div className={cn("flex items-center gap-2", compact && "min-w-0")}>
      <button
        type="button"
        onClick={() => void handleCopy()}
        className={cn(
          "inline-flex items-center gap-1.5 font-medium transition-colors",
          compact ? "text-[11px] leading-4" : "text-[13px]",
          copied ? "text-primary" : "text-foreground hover:text-primary",
        )}
        aria-label={t("fields.copyTotp")}
      >
        {copied ? <Check className="h-3.5 w-3.5 shrink-0" /> : <Copy className="h-3.5 w-3.5 shrink-0" />}
        <span className="code-text tracking-[0.14em]">{grouped}</span>
      </button>
      <span
        className="relative h-4 w-4 shrink-0"
        title={`${remaining}s`}
        aria-label={`${remaining}s`}
      >
        <svg viewBox="0 0 16 16" className="h-4 w-4 -rotate-90">
          <circle
            cx="8"
            cy="8"
            r="6"
            fill="none"
            stroke="currentColor"
            className="text-white/10"
            strokeWidth="2"
          />
          <circle
            cx="8"
            cy="8"
            r="6"
            fill="none"
            stroke="currentColor"
            className="text-primary"
            strokeWidth="2"
            strokeDasharray={`${progress * 37.7} 37.7`}
            strokeLinecap="round"
          />
        </svg>
      </span>
    </div>
  );
}
