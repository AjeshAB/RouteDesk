import type { Insight } from "@/lib/api/generated";
import { formatDuration } from "@/lib/format/duration";
import { formatLoss, formatMs, formatUptime } from "@/lib/format/measurements";

/** Says what is likely to happen with a link, and why. */
export function describeInsight(insight: Insight): {
  title: string;
  text: string;
} {
  const { outlook, reason } = insight;
  const before = insight.before ?? 0;
  const now = insight.now ?? 0;
  if (outlook === "steady" || !reason) {
    return {
      title: "Likely to stay healthy",
      text: "Hardly any trouble in the last 4 weeks.",
    };
  }
  const isWorse = outlook === "at_risk";
  switch (reason) {
    case "downtime": {
      const uptime = `uptime ${isWorse ? "fell" : "rose"} from ${formatUptime(100 - before)} to ${formatUptime(100 - now)}`;
      const expected = insight.expected_down_seconds
        ? ` If this goes on, expect about ${formatDuration(insight.expected_down_seconds)} without it next week.`
        : "";
      return {
        title: isWorse ? "Likely to go down again" : "Recovering",
        text: `In the last 7 days, ${uptime}.${expected}`,
      };
    }
    case "loss":
      return {
        title: isWorse ? "Likely to get worse" : "Losing fewer packets",
        text: `${formatLoss(now)} of packets were lost in the last 7 days, ${isWorse ? "up" : "down"} from ${formatLoss(before)}.${isWorse ? " Calls and video may break up." : ""}`,
      };
    case "latency":
      return {
        title: isWorse ? "Getting slower" : "Getting faster",
        text: `Answers took ${formatMs(now)} in the last 7 days, ${isWorse ? "up" : "down"} from ${formatMs(before)}.`,
      };
  }
}
