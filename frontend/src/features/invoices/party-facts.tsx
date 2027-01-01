import type { Party } from "@/lib/api/generated";

/** Seller or buyer, as printed on the invoice. */
export function PartyFacts({ label, party }: { label: string; party: Party }) {
  return (
    <div className="min-w-0">
      <p className="text-ink-muted text-sm">{label}</p>
      <p className="font-semibold">{party.name}</p>
      {party.address.map((line, index) => (
        <p key={index}>{line}</p>
      ))}
      {party.region && <p>State: {party.region}</p>}
      {party.tax_number && (
        <p>
          {party.tax_number_label}: {party.tax_number}
        </p>
      )}
    </div>
  );
}
