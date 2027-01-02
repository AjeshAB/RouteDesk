"use client";

import { useState } from "react";

import { CurrentUserProvider } from "@/features/auth/current-user-provider";
import { DashboardView } from "@/features/dashboard/dashboard-view";
import {
  RecentTickets,
  type TicketGroup,
} from "@/features/dashboard/recent-tickets";
import { SampleContext } from "@/features/dashboard/sample-context";
import type { CurrentUserResponse } from "@/lib/api/generated";

import { sampleDashboard } from "./sample-dashboard";

/** Nobody. Parts of the dashboard ask which portal they are in. */
const VISITOR: CurrentUserResponse = {
  id: "visitor",
  email: "",
  full_name: "Visitor",
  portal: "customer",
  role_names: [],
  permissions: [],
  must_change_password: false,
  two_factor_enabled: false,
  must_set_up_two_factor: false,
};

/** The dashboard with made-up data. Asks the API for nothing. */
export default function DemoDashboard() {
  const [sample] = useState(() => sampleDashboard(new Date()));
  const [group, setGroup] = useState<TicketGroup>("");
  return (
    <CurrentUserProvider user={VISITOR}>
      <SampleContext value={true}>
        <DashboardView
          dashboard={sample.dashboard}
          performance={sample.performance}
          tickets={
            <RecentTickets
              tickets={sample.tickets.filter(
                (ticket) => !group || ticket.status_group === group,
              )}
              group={group}
              onGroup={setGroup}
            />
          }
        />
      </SampleContext>
    </CurrentUserProvider>
  );
}
