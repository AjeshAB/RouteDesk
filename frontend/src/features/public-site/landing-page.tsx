import { BeforeAfter } from "./before-after";
import { ClosingCall } from "./closing-call";
import { ConnectionSteps } from "./connection-steps";
import { FactStrip } from "./fact-strip";
import { FeatureTiles } from "./feature-tiles";
import { Hero } from "./hero";
import { Insights } from "./insights";
import { OpenSource } from "./open-source";
import { Portals } from "./portals";
import { Questions } from "./questions";
import { Security } from "./security";

/** Everything on the landing page, top to bottom. */
export function LandingPage() {
  return (
    <>
      <Hero />
      <FactStrip />
      <BeforeAfter />
      <FeatureTiles />
      <Insights />
      <ConnectionSteps />
      <Portals />
      <Security />
      <OpenSource />
      <Questions />
      <ClosingCall />
    </>
  );
}
