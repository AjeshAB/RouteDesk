"use client";

import { Plus, X } from "lucide-react";

import { Button } from "@/components/ui/button";
import { TextInput } from "@/components/ui/text-input";
import type { Holiday } from "@/lib/api/generated";

interface HolidaysFieldProps {
  value: Holiday[];
  error?: string;
  onChange: (holidays: Holiday[]) => void;
}

/** Days on which nobody works. */
export function HolidaysField({ value, error, onChange }: HolidaysFieldProps) {
  const change = (at: number, part: Partial<Holiday>) =>
    onChange(
      value.map((item, index) => (index === at ? { ...item, ...part } : item)),
    );
  return (
    <fieldset className="flex flex-col gap-2">
      <legend className="mb-1.5 font-medium">Holidays</legend>
      {value.length === 0 && (
        <p className="text-ink-muted">No holidays entered yet.</p>
      )}
      {value.map((holiday, index) => (
        <div key={index} className="flex items-center gap-2">
          <TextInput
            type="date"
            required
            aria-label={`Day of holiday ${index + 1}`}
            className="max-w-44"
            value={holiday.day}
            onChange={(event) => change(index, { day: event.target.value })}
          />
          <TextInput
            required
            aria-label={`Name of holiday ${index + 1}`}
            placeholder="Republic Day"
            value={holiday.name}
            onChange={(event) => change(index, { name: event.target.value })}
          />
          <Button
            look="quiet"
            className="px-3"
            aria-label={`Remove holiday ${index + 1}`}
            onClick={() => onChange(value.filter((_, at) => at !== index))}
          >
            <X size={18} aria-hidden />
          </Button>
        </div>
      ))}
      {error && <p className="text-bad text-sm">{error}</p>}
      <div>
        <Button onClick={() => onChange([...value, { day: "", name: "" }])}>
          <Plus size={18} aria-hidden />
          Add holiday
        </Button>
      </div>
    </fieldset>
  );
}
