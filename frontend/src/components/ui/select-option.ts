/** One entry of a drop-down list. */
export interface SelectOption {
  value: string;
  label: string;
  /** Heading above it. Entries of one group have to stand together. */
  group?: string;
}
