"use client";

import { useState } from "react";

import { SelectField } from "@/components/ui/select-field";
import { TextField } from "@/components/ui/text-field";
import type { Cycle, CycleUnit, Timing } from "@/lib/api/generated";
import { toNumber } from "@/lib/format/to-number";

interface CycleFieldsProps {
  value: Cycle;
  errors?: Record<string, string>;
  onChange: (cycle: Cycle) => void;
}

/** Common cycles by their number of months. */
const MONTHS: Record<string, string> = {
  "1": "Every month",
  "3": "Every 3 months",
  "6": "Every 6 months",
  "12": "Every year",
};

/** How often a charge is invoiced, and what its price covers. */
export function CycleFields({
  value,
  errors = {},
  onChange,
}: CycleFieldsProps) {
  const isCommon = value.unit === "month" && String(value.bill_every) in MONTHS;
  const [isCustom, setIsCustom] = useState(value.unit !== "once" && !isCommon);
  const choice =
    value.unit === "once"
      ? "once"
      : isCustom
        ? "custom"
        : String(value.bill_every);
  const isWhole = value.price_every === value.bill_every;

  /** Changes the length, and keeps a price for the whole period for the whole. */
  function setLength(bill_every: number, unit: CycleUnit) {
    const price_every = isWhole && value.bill_every > 1 ? bill_every : 1;
    onChange({ ...value, unit, bill_every, price_every });
  }

  return (
    <>
      <SelectField
        label="Invoiced"
        error={errors.bill_every}
        options={[
          { value: "once", label: "Once" },
          ...Object.entries(MONTHS).map(([months, label]) => ({
            value: months,
            label,
          })),
          { value: "custom", label: "Another period" },
        ]}
        value={choice}
        onChange={(next) => {
          setIsCustom(next === "custom");
          if (next === "once") onChange({ ...value, unit: "once" });
          else if (next === "custom")
            setLength(value.bill_every, value.unit === "day" ? "day" : "month");
          else setLength(Number(next), "month");
        }}
      />
      {choice === "custom" && (
        <div className="grid grid-cols-2 gap-3">
          <TextField
            label="Every"
            type="number"
            min={1}
            required
            value={value.bill_every || ""}
            onChange={(text) => setLength(toNumber(text) ?? 0, value.unit)}
          />
          <SelectField
            label="Unit"
            options={[
              { value: "month", label: "Months" },
              { value: "day", label: "Days" },
            ]}
            value={value.unit}
            onChange={(unit) => setLength(value.bill_every, unit as CycleUnit)}
          />
        </div>
      )}
      {value.unit !== "once" && (
        <>
          {value.bill_every > 1 && (
            <SelectField
              label="The price is for"
              error={errors.price_every}
              options={[
                {
                  value: "1",
                  label: value.unit === "day" ? "One day" : "One month",
                },
                { value: "whole", label: "The whole period" },
              ]}
              value={isWhole ? "whole" : "1"}
              onChange={(next) =>
                onChange({
                  ...value,
                  price_every: next === "whole" ? value.bill_every : 1,
                })
              }
            />
          )}
          <SelectField
            label="When"
            options={[
              { value: "advance", label: "In advance, when a period starts" },
              { value: "arrears", label: "Afterwards, when a period is over" },
            ]}
            value={value.timing}
            onChange={(timing) =>
              onChange({ ...value, timing: timing as Timing })
            }
          />
        </>
      )}
    </>
  );
}
