import { useQuery } from "@tanstack/react-query";

import { unwrap } from "@/lib/api/client";
import {
  listFields,
  type FieldGroupResponse,
  type RecordKind,
} from "@/lib/api/generated";

/** The optional details of every kind of record, as the backend describes them. */
export function useAllFields() {
  return useQuery({
    queryKey: ["fields"],
    queryFn: () => unwrap(listFields()),
    // Changes only when a new version of the API is installed.
    staleTime: Infinity,
  });
}

/** The optional details of one kind of record, by heading. */
export function useRecordFields(record: RecordKind): FieldGroupResponse[] {
  const fields = useAllFields();
  return fields.data?.find((item) => item.record === record)?.groups ?? [];
}
