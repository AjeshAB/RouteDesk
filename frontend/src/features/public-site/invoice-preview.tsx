/** A made-up invoice with GST that gets stamped as paid. */
export function InvoicePreview() {
  return (
    <div className="border-line bg-panel relative flex h-full flex-col gap-1.5 rounded-2xl border px-4 py-3.5 text-xs">
      <div className="flex justify-between">
        <strong>Invoice INV-0042</strong>
        <span className="text-ink-muted">Sample</span>
      </div>
      <Line label="Leased line, 100 Mbps" amount="₹12,000.00" />
      <Line label="IGST 18%" amount="₹2,160.00" />
      <div className="border-line flex justify-between border-t pt-1.5 font-bold">
        <span>Total</span>
        <span>₹14,160.00</span>
      </div>
      <span className="site-stamp border-good-mark text-good-mark absolute right-4 bottom-3.5 rounded-lg border-[3px] px-3 py-1 text-base font-bold tracking-[0.1em]">
        PAID
      </span>
    </div>
  );
}

function Line({ label, amount }: { label: string; amount: string }) {
  return (
    <div className="text-ink-soft flex justify-between">
      <span>{label}</span>
      <span>{amount}</span>
    </div>
  );
}
