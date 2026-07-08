export interface AppError {
  code: string;
  message: string;
}

export function isAppError(err: unknown): err is AppError {
  return (
    typeof err === "object" &&
    err !== null &&
    "code" in err &&
    "message" in err
  );
}

export function formatError(err: unknown): string {
  if (isAppError(err)) {
    return err.message;
  }
  if (err instanceof Error) {
    return err.message;
  }
  return String(err);
}

export function getErrorCode(err: unknown): string | null {
  if (isAppError(err)) {
    return err.code;
  }
  return null;
}

export function getErrorHint(code: string | null): string {
  switch (code) {
    case "auth":
      return "Authentication failed. Check your API key in project settings.";
    case "network":
      return "Network error. Check your internet connection and try again.";
    case "not_found":
      return "Resource not found. It may have been deleted.";
    case "validation":
      return "Invalid input. Please check your settings.";
    case "sidecar":
      return "A required tool (FFmpeg/yt-dlp/whisper) encountered an error.";
    default:
      return "";
  }
}
