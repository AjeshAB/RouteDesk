"use client";

import { useState } from "react";

import { Alert } from "@/components/ui/alert";
import { FileField } from "@/components/ui/file-field";
import { FormDialog } from "@/components/ui/form-dialog";
import { ACCEPTED_ENDINGS } from "@/features/files/accepted-files";
import {
  useSaveWithFiles,
  type NewFile,
} from "@/features/files/use-save-with-files";
import { IspSelect } from "@/features/isps/isp-select";
import { ApiError } from "@/lib/api/api-error";
import { unwrap } from "@/lib/api/client";
import {
  createIspPayment,
  type IspDue,
  type IspPaymentInput,
  type ListMeaning,
} from "@/lib/api/generated";
import { useFormState } from "@/lib/use-form-state";

import { PaymentFields } from "./payment-fields";
import { paymentForDues, valuesToPayment } from "./payment-form";

const FILES: { meaning: ListMeaning; label: string }[] = [
  { meaning: "payment_proof", label: "Payment proof" },
  { meaning: "isp_bill", label: "ISP's invoice" },
];

/** Records one payment for everything in `dues`, with its files. */
export function RecordPaymentDialog({
  dues,
  onClose,
  onRecorded,
}: {
  dues: IspDue[];
  onClose: () => void;
  onRecorded: () => void;
}) {
  const save = useSaveWithFiles("isp_payment", (body: IspPaymentInput) =>
    unwrap(createIspPayment({ body })),
  );
  const [values, setValue] = useFormState(paymentForDues(dues));
  const [files, setFiles] = useState<NewFile[]>([]);
  const error = save.error ? ApiError.from(save.error) : null;
  const ispName = dues.find((due) => due.isp_name)?.isp_name;

  return (
    <FormDialog
      title={ispName ? `Payment to ${ispName}` : "Payment to an ISP"}
      submitLabel={save.isSaved ? "Add the files" : "Record payment"}
      isBusy={save.isPending}
      error={error}
      onSubmit={() =>
        save.mutate(
          { input: valuesToPayment(values), files },
          { onSuccess: onRecorded },
        )
      }
      // Once it is recorded, what was ticked is no longer due.
      onClose={save.isSaved ? onRecorded : onClose}
    >
      {save.isSaved ? (
        <Alert tone="good">
          The payment is recorded. Only its files are missing. You can also add
          them later on its page.
        </Alert>
      ) : (
        <>
          {!ispName && (
            <IspSelect
              error={error?.fields.isp_id}
              value={values.ispId}
              onChange={(id) => setValue("ispId", id)}
            />
          )}
          <PaymentFields
            currency={dues[0]?.currency ?? "INR"}
            values={values}
            errors={error?.fields}
            onChange={setValue}
          />
        </>
      )}
      {FILES.map(({ meaning, label }) => (
        <FileField
          key={meaning}
          label={label}
          accept={ACCEPTED_ENDINGS}
          disabled={save.isPending}
          onPick={(picked) =>
            setFiles((current) => [
              ...current.filter((item) => item.meaning !== meaning),
              ...picked.map((file) => ({ file, meaning })),
            ])
          }
        />
      ))}
    </FormDialog>
  );
}
