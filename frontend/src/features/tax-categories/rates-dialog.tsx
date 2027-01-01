"use client";

import { Plus, X } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { FormDialog } from "@/components/ui/form-dialog";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { RateInput, Situation, TaxCategory } from "@/lib/api/generated";
import { today } from "@/lib/format/date";
import { toNumber } from "@/lib/format/to-number";

import { rateSetOn } from "./rate-sets";
import { SITUATIONS } from "./situations";
import { useSetTaxRates } from "./use-set-tax-rates";

/** Sets new rates from a day on. Starts from the current ones. */
export function RatesDialog({
  category,
  onClose,
}: {
  category: TaxCategory;
  onClose: () => void;
}) {
  const save = useSetTaxRates(category.id);
  const [validFrom, setValidFrom] = useState(today());
  const [rates, setRates] = useState<RateInput[]>(
    () => rateSetOn(category.rates, today())?.rates ?? [],
  );
  const error = save.error ? ApiError.from(save.error) : null;

  function change(index: number, changes: Partial<RateInput>) {
    setRates(
      rates.map((rate, at) => (at === index ? { ...rate, ...changes } : rate)),
    );
  }

  return (
    <FormDialog
      title={`New rates for ${category.name}`}
      submitLabel="Save rates"
      isBusy={save.isPending}
      error={error}
      onSubmit={() =>
        save.mutate({ valid_from: validFrom, rates }, { onSuccess: onClose })
      }
      onClose={onClose}
    >
      <TextField
        label="First day"
        hint="Invoices from this day on use the new rates. Older invoices stay as they are."
        type="date"
        required
        error={error?.fields.valid_from}
        value={validFrom}
        onChange={setValidFrom}
      />
      {(Object.keys(SITUATIONS) as Situation[]).map((situation) => (
        <fieldset key={situation} className="border-line border-t pt-3">
          <legend className="sr-only">{SITUATIONS[situation]}</legend>
          <div className="flex items-center justify-between gap-2">
            <p className="font-semibold" aria-hidden>
              {SITUATIONS[situation]}
            </p>
            <Button
              look="quiet"
              aria-label={`Add a tax for: ${SITUATIONS[situation]}`}
              onClick={() =>
                setRates([...rates, { situation, name: "", rate_bp: 0 }])
              }
            >
              <Plus size={18} aria-hidden />
              Add tax
            </Button>
          </div>
          {rates.map(
            (rate, index) =>
              rate.situation === situation && (
                <div
                  key={index}
                  className="grid grid-cols-[1fr_1fr_auto] items-end gap-3 pb-2"
                >
                  <TextField
                    label="Name"
                    required
                    value={rate.name}
                    onChange={(name) => change(index, { name })}
                  />
                  <TextField
                    label="Rate (%)"
                    type="number"
                    min={0}
                    max={100}
                    step={0.01}
                    required
                    value={rate.rate_bp / 100}
                    onChange={(text) =>
                      change(index, {
                        rate_bp: Math.round((toNumber(text) ?? 0) * 100),
                      })
                    }
                  />
                  <Button
                    look="quiet"
                    aria-label={`Remove ${rate.name || "this tax"}`}
                    onClick={() =>
                      setRates(rates.filter((_, at) => at !== index))
                    }
                  >
                    <X size={18} aria-hidden />
                  </Button>
                </div>
              ),
          )}
        </fieldset>
      ))}
      {error?.fields.rates && (
        <p className="text-bad text-sm">{error.fields.rates}</p>
      )}
    </FormDialog>
  );
}
