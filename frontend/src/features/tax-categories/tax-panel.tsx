"use client";

import { Plus } from "lucide-react";
import { useState } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { Loading } from "@/components/ui/loading";
import { Panel } from "@/components/ui/panel";
import { useCan } from "@/features/auth/current-user-provider";

import { TaxCategoryCard } from "./tax-category-card";
import { TaxCategoryDialog } from "./tax-category-dialog";
import { useTaxCategories } from "./use-tax-categories";

/** Tax rates, which an administrator can change without new software. */
export function TaxPanel() {
  const categories = useTaxCategories();
  const canEdit = useCan("settings.edit");
  const [isAdding, setIsAdding] = useState(false);
  return (
    <Panel
      title="Tax"
      description="What is sold, and which tax is added. Check changes with your accountant."
      actions={
        canEdit && (
          <Button icon={Plus} onClick={() => setIsAdding(true)}>
            Add tax category
          </Button>
        )
      }
    >
      <ErrorAlert error={categories.error} />
      {categories.isPending && <Loading />}
      {categories.data && (
        <ul className="flex flex-col gap-4">
          {categories.data.map((category) => (
            <TaxCategoryCard
              key={category.id}
              category={category}
              canEdit={canEdit}
            />
          ))}
        </ul>
      )}
      {isAdding && <TaxCategoryDialog onClose={() => setIsAdding(false)} />}
    </Panel>
  );
}
