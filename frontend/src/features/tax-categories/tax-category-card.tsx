"use client";

import { Pencil, Percent } from "lucide-react";
import { useState } from "react";

import { Badge } from "@/components/ui/badge";
import { Button } from "@/components/ui/button";
import type { TaxCategory } from "@/lib/api/generated";

import { RateSetView } from "./rate-set-view";
import { rateSets } from "./rate-sets";
import { RatesDialog } from "./rates-dialog";
import { TaxCategoryDialog } from "./tax-category-dialog";

/** One tax category with its current, coming and past rates. */
export function TaxCategoryCard({
  category,
  canEdit,
}: {
  category: TaxCategory;
  canEdit: boolean;
}) {
  const [open, setOpen] = useState<"details" | "rates" | null>(null);
  return (
    <li className="border-line flex flex-col gap-3 border-t pt-3">
      <div className="flex flex-wrap items-start justify-between gap-3">
        <div>
          <p className="flex items-center gap-2 font-semibold">
            {category.name}
            {!category.is_active && <Badge>Hidden</Badge>}
          </p>
          <p className="text-ink-muted text-sm">
            {[
              category.service_code
                ? `Service code ${category.service_code}`
                : "No service code",
              category.place_rule === "site"
                ? "taxed by the state of the site"
                : "taxed by the state of the customer",
            ]
              .filter(Boolean)
              .join(", ")}
          </p>
        </div>
        {canEdit && (
          <div className="flex gap-2">
            <Button
              icon={Pencil}
              aria-label={`Edit ${category.name}`}
              onClick={() => setOpen("details")}
            >
              Edit
            </Button>
            <Button
              icon={Percent}
              aria-label={`New rates for ${category.name}`}
              onClick={() => setOpen("rates")}
            >
              New rates
            </Button>
          </div>
        )}
      </div>
      {category.rates.length === 0 && (
        <p className="text-ink-muted">No rates, so nothing is taxed.</p>
      )}
      {rateSets(category.rates).map((set) => (
        <RateSetView key={set.validFrom} set={set} />
      ))}
      {open === "details" && (
        <TaxCategoryDialog category={category} onClose={() => setOpen(null)} />
      )}
      {open === "rates" && (
        <RatesDialog category={category} onClose={() => setOpen(null)} />
      )}
    </li>
  );
}
