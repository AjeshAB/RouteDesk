"use client";

import { Menu, X } from "lucide-react";
import { useState } from "react";

import { Fold } from "@/components/ui/fold";

import type { Place } from "./find-place";
import { Logo } from "./logo";
import type { NavigationArea } from "./navigation";
import { PageLinks } from "./page-links";

interface PhoneMenuProps {
  areas: NavigationArea[];
  place: Place | undefined;
}

/** The whole menu for narrow screens, behind a button. One area is open at a time. */
export function PhoneMenu({ areas, place }: PhoneMenuProps) {
  const [isOpen, setIsOpen] = useState(false);
  const Icon = isOpen ? X : Menu;
  return (
    <div className="rounded-panel border-line bg-panel border px-3 py-2 lg:hidden">
      <div className="flex items-center justify-between">
        <Logo />
        <button
          type="button"
          aria-expanded={isOpen}
          aria-label="Menu"
          onClick={() => setIsOpen(!isOpen)}
          className="rounded-control grid size-11 place-items-center"
        >
          <Icon aria-hidden />
        </button>
      </div>
      {isOpen && (
        <nav aria-label="Main" className="fade-in divide-line divide-y pt-2">
          {areas.map((area) => (
            <Fold
              key={area.label}
              name="areas"
              isOpen={area.label === place?.area.label}
              title={
                <span className="flex items-center gap-3">
                  <area.icon size={18} aria-hidden />
                  {area.label}
                </span>
              }
            >
              <div className="pb-3 pl-5">
                <PageLinks
                  area={area}
                  current={place?.item}
                  onOpen={() => setIsOpen(false)}
                />
              </div>
            </Fold>
          ))}
        </nav>
      )}
    </div>
  );
}
