import type {
  TicketCondition,
  TicketQuery,
  TicketViewSettings,
} from "@/lib/api/generated";

/** What a view shows, with nothing left out. */
export interface ViewSettings extends Required<TicketViewSettings> {
  query: Required<TicketQuery> & { conditions: Required<TicketCondition>[] };
}

/**
 * Fills in what is missing, always in the same order, so that two settings can
 * be compared as text.
 */
export function completeSettings(settings: TicketViewSettings): ViewSettings {
  const { query } = settings;
  return {
    layout: settings.layout,
    query: {
      search: query.search || null,
      conditions: (query.conditions ?? []).map((condition) => ({
        field: condition.field,
        operator: condition.operator,
        values: condition.values ?? [],
      })),
      sort: query.sort
        ? {
            field: query.sort.field,
            is_descending: query.sort.is_descending,
          }
        : null,
    },
    columns: settings.columns ?? [],
    card_fields: settings.card_fields ?? [],
    group_by: settings.group_by ?? null,
    board_by: settings.board_by ?? null,
    column_order: settings.column_order ?? [],
    hidden_columns: settings.hidden_columns ?? [],
  };
}

/** Whether two views show the same. */
export function isSameSettings(a: ViewSettings, b: ViewSettings): boolean {
  return JSON.stringify(a) === JSON.stringify(b);
}

/** Reads settings from an address. Returns `null` for anything else. */
export function parseSettings(text: string | null): ViewSettings | null {
  if (!text) return null;
  try {
    const settings = completeSettings(JSON.parse(text) as TicketViewSettings);
    const lists = [
      settings.columns,
      settings.card_fields,
      settings.column_order,
      settings.hidden_columns,
    ];
    return lists.every(Array.isArray) ? settings : null;
  } catch {
    return null;
  }
}
