"use client";

import dynamic from "next/dynamic";

import { Loading } from "@/components/ui/loading";

/**
 * Draws the demo in the browser only, because its times follow the clock and the
 * time zone of the visitor.
 */
export const DemoLoader = dynamic(() => import("./demo-dashboard"), {
  ssr: false,
  loading: () => <Loading />,
});
