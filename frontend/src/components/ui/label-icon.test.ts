import { Check, CircleMinus, Plus, Save, Send, Trash2 } from "lucide-react";
import { expect, test } from "vitest";

import { labelIcon } from "./label-icon";

test("picks an icon by the first words of a label", () => {
  expect(labelIcon("Save changes")).toBe(Save);
  expect(labelIcon("Save")).toBe(Save);
  expect(labelIcon("Add contact")).toBe(Plus);
  expect(labelIcon("Create role")).toBe(Plus);
  expect(labelIcon("Delete role set")).toBe(Trash2);
  expect(labelIcon("Issue credit note")).toBe(Send);
  expect(labelIcon("Take off the list")).toBe(CircleMinus);
});

test("matches whole words only", () => {
  expect(labelIcon("Address book")).toBe(Check);
  expect(labelIcon("Saved")).toBe(Check);
});

test("gives a tick to labels it does not know", () => {
  expect(labelIcon("Apply")).toBe(Check);
});
