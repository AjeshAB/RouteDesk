/** The RouteDesk mark and name. */
export function Logo({ caption }: { caption?: string }) {
  return (
    <span className="flex items-center gap-3">
      <svg aria-hidden width="36" height="36" viewBox="0 0 36 36">
        <rect width="36" height="36" rx="11" className="fill-brand" />
        <path
          d="M10 26V14a4 4 0 014-4h5a5 5 0 010 10h-9M19 20l7 6"
          fill="none"
          stroke="#fff"
          strokeWidth="3"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
      <span>
        <strong className="block text-lg leading-tight">RouteDesk</strong>
        {caption && (
          <span className="text-ink-muted block text-sm">{caption}</span>
        )}
      </span>
    </span>
  );
}
