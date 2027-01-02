import { X } from "lucide-react";

import { Button, ButtonLink } from "./button";
import { ErrorAlert } from "./error-alert";
import { labelIcon } from "./label-icon";

interface FormFooterProps {
  submitLabel: string;
  /** Where "Cancel" leads. */
  cancelHref: string;
  isBusy: boolean;
  error: unknown;
}

/**
 * The end of a form that fills a page: what went wrong, and the buttons. They
 * stay in view, so that nobody has to scroll to save.
 */
export function FormFooter({
  submitLabel,
  cancelHref,
  isBusy,
  error,
}: FormFooterProps) {
  return (
    <>
      <ErrorAlert error={error} />
      <div className="rounded-control border-line bg-panel sticky bottom-3 z-10 flex justify-end gap-2 border p-2 shadow-md">
        <ButtonLink icon={X} href={cancelHref}>
          Cancel
        </ButtonLink>
        <Button
          type="submit"
          look="primary"
          icon={labelIcon(submitLabel)}
          isBusy={isBusy}
        >
          {submitLabel}
        </Button>
      </div>
    </>
  );
}
