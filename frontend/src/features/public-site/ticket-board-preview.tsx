/** A ticket that moves from Open to In progress to Closed. */
export function TicketBoardPreview() {
  return (
    <div className="border-line bg-panel flex h-full flex-col gap-2 rounded-2xl border p-3">
      <div className="text-ink-muted grid grid-cols-3 gap-2.5 text-[11px] font-bold">
        <span>Open</span>
        <span>In progress</span>
        <span>Closed</span>
      </div>
      <div className="relative grid flex-1 grid-cols-3 gap-2.5">
        <span className="bg-well rounded-[10px]" />
        <span className="bg-well rounded-[10px]" />
        <span className="bg-well rounded-[10px]" />
        <span className="site-move border-brand bg-panel absolute top-2 left-0 w-[calc((100%-20px)/3)] rounded-[10px] border p-2 text-[11px] font-semibold">
          New link, Branch 031
        </span>
      </div>
    </div>
  );
}
