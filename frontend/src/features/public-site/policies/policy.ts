/** One part of a policy, with its own heading. */
export interface PolicySection {
  /** Its name in the address, for the list "On this page". */
  id: string;
  heading: string;
  text: string;
}

/**
 * The terms, privacy policy or refund policy. The wording is a draft that the
 * company has to have checked before the site goes live.
 */
export interface Policy {
  title: string;
  intro: string;
  sections: PolicySection[];
}
