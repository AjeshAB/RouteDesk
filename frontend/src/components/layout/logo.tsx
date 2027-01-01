import { classNames } from "@/lib/class-names";

interface LogoProps {
  /** A line below the name. */
  caption?: string;
  /** Leaves out the name on wide screens, except for screen readers. */
  isMarkOnly?: boolean;
}

/** The RouteDesk mark and name. */
export function Logo({ caption, isMarkOnly = false }: LogoProps) {
  return (
    <span className="flex items-center gap-3">
      <svg aria-hidden width="36" height="36" viewBox="0 0 36 36">
        <rect width="36" height="36" rx="11" className="fill-brand" />
        <path
          d="M10 26V14a4 4 0 014-4h5a5 5 0 010 10h-9M19 20l7 6"
          fill="none"
          className="stroke-on-brand"
          strokeWidth="3"
          strokeLinecap="round"
          strokeLinejoin="round"
        />
      </svg>
      <span className={classNames(isMarkOnly && "lg:sr-only")}>
        <strong className="block text-lg leading-tight">RouteDesk</strong>
        {caption && (
          <span className="text-ink-muted block text-sm">{caption}</span>
        )}
      </span>
    </span>
  );
}
