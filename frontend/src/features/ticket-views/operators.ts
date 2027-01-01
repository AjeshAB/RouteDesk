import type {
  FieldType,
  TicketCondition,
  TicketField,
  TicketOperator,
} from "@/lib/api/generated";

/** A comparison as people read it, and how many values it takes. */
export interface OperatorInfo {
  operator: TicketOperator;
  label: string;
  /** "many" for any number of values, from one on. */
  takes: 0 | 1 | 2 | "many";
}

const IS_FILLED: OperatorInfo = {
  operator: "is_filled",
  label: "is filled in",
  takes: 0,
};

const IS_EMPTY: OperatorInfo[] = [
  { operator: "is_empty", label: "is empty", takes: 0 },
  IS_FILLED,
];

const TEXT: OperatorInfo[] = [
  { operator: "contains", label: "contains", takes: 1 },
  { operator: "not_contains", label: "does not contain", takes: 1 },
  { operator: "is", label: "is", takes: 1 },
  { operator: "is_not", label: "is not", takes: 1 },
  ...IS_EMPTY,
];

const OPERATORS: Record<FieldType, OperatorInfo[]> = {
  text: TEXT,
  long_text: TEXT,
  choice: [
    { operator: "is_any_of", label: "is one of", takes: "many" },
    { operator: "is_none_of", label: "is none of", takes: "many" },
    ...IS_EMPTY,
  ],
  number: [
    { operator: "is", label: "is", takes: 1 },
    { operator: "at_least", label: "is at least", takes: 1 },
    { operator: "at_most", label: "is at most", takes: 1 },
    { operator: "between", label: "is between", takes: 2 },
    ...IS_EMPTY,
  ],
  date: [
    { operator: "last_days", label: "is in the last days", takes: 1 },
    { operator: "next_days", label: "is in the next days", takes: 1 },
    { operator: "is", label: "is on", takes: 1 },
    { operator: "before", label: "is before", takes: 1 },
    { operator: "after", label: "is after", takes: 1 },
    { operator: "between", label: "is between", takes: 2 },
    ...IS_EMPTY,
  ],
  yes_no: [
    { operator: "is_yes", label: "is yes", takes: 0 },
    { operator: "is_no", label: "is no or empty", takes: 0 },
  ],
};

/** The comparisons that fit a kind of field. The first one is the usual one. */
export function operatorsFor(kind: FieldType): OperatorInfo[] {
  return OPERATORS[kind];
}

/** A new filter for a field, which still needs its values. */
export function startCondition(field: TicketField): Required<TicketCondition> {
  const [usual = IS_FILLED] = operatorsFor(field.kind);
  return { field: field.key, operator: usual.operator, values: [] };
}

/** Whether a filter has all the values that it needs. */
function isComplete(
  condition: Required<TicketCondition>,
  fields: TicketField[],
): boolean {
  const field = fields.find(({ key }) => key === condition.field);
  // A view can use a field that was hidden since. The server still knows it.
  if (!field) return true;
  const takes = operatorsFor(field.kind).find(
    ({ operator }) => operator === condition.operator,
  )?.takes;
  const count = condition.values.filter((value) => value.trim()).length;
  return takes === "many" ? count > 0 : count === takes;
}

/** Leaves out filters that somebody is still filling in. */
export function completeConditions(
  conditions: Required<TicketCondition>[],
  fields: TicketField[],
): Required<TicketCondition>[] {
  return conditions.filter((condition) => isComplete(condition, fields));
}
