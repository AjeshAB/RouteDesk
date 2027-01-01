import { Button, ButtonLink } from "./button";
import { ErrorAlert } from "./error-alert";

interface FormFooterProps {
  submitLabel: string;
  /** Where "Cancel" leads. */
  cancelHref: string;
  isBusy: boolean;
  error: unknown;
}

/** The end of a form that fills a page: what went wrong, and the buttons. */
export function FormFooter({
  submitLabel,
  cancelHref,
  isBusy,
  error,
}: FormFooterProps) {
  return (
    <>
      <ErrorAlert error={error} />
      <div className="flex justify-end gap-2">
        <ButtonLink href={cancelHref}>Cancel</ButtonLink>
        <Button type="submit" look="primary" isBusy={isBusy}>
          {submitLabel}
        </Button>
      </div>
    </>
  );
}
