import { LogIn, RefreshCw } from "lucide-react";
import { formatError, getErrorCode, getErrorHint } from "../lib/api/errors";

interface ErrorAlertProps {
  error: unknown;
  onRetry?: () => void;
  onDismiss?: () => void;
}

export default function ErrorAlert({ error, onRetry, onDismiss }: ErrorAlertProps) {
  const message = formatError(error);
  const code = getErrorCode(error);
  const hint = getErrorHint(code);

  return (
    <div className="bg-red-900/40 border border-red-800/50 rounded-lg p-3 text-sm text-red-300 flex items-start gap-2">
      <LogIn className="w-4 h-4 mt-0.5 shrink-0 text-red-400" />
      <div className="flex-1 min-w-0">
        <p>{message}</p>
        {hint && <p className="text-xs text-red-400/70 mt-1">{hint}</p>}
      </div>
      <div className="flex items-center gap-1 shrink-0">
        {onRetry && (
          <button
            onClick={onRetry}
            className="p-1 hover:bg-red-800/50 rounded transition-colors"
            title="Retry"
          >
            <RefreshCw className="w-3.5 h-3.5" />
          </button>
        )}
        {onDismiss && (
          <button
            onClick={onDismiss}
            className="p-1 hover:bg-red-800/50 rounded transition-colors text-red-400/70 hover:text-red-300"
            title="Dismiss"
          >
            &times;
          </button>
        )}
      </div>
    </div>
  );
}
