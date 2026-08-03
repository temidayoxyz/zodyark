import { AlertCircle } from "lucide-react";
import type { AppError } from "../types-generated/contracts";

export function InlineError({ error, retry }: { error: unknown; retry?: () => void }) {
  const appError = error as Partial<AppError>;
  const message =
    appError.user_message ??
    (error instanceof Error ? error.message : "The action could not be completed.");
  return (
    <div className="inline-error" role="alert">
      <AlertCircle aria-hidden="true" size={18} />
      <div>
        <strong>{message}</strong>
        {appError.code && <span>Reference: {appError.code}</span>}
      </div>
      {retry && (
        <button className="button ghost small" onClick={retry}>
          Try again
        </button>
      )}
    </div>
  );
}
