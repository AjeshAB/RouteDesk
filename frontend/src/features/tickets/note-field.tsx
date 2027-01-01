"use client";

import { useRef, useState } from "react";

import { Field } from "@/components/ui/field";
import { TextArea } from "@/components/ui/text-area";

import { completeMention, mentionBefore, suggestPeople } from "./mentions";
import { useTicketPeople } from "./use-ticket-people";

interface NoteFieldProps {
  value: string;
  error?: string;
  onChange: (text: string) => void;
}

/** The text of an internal note, in which an @ offers the names of colleagues. */
export function NoteField({ value, error, onChange }: NoteFieldProps) {
  const people = useTicketPeople().data ?? [];
  const input = useRef<HTMLTextAreaElement>(null);
  const [caret, setCaret] = useState(0);
  const typed = mentionBefore(value, caret);
  const offered = typed === null ? [] : suggestPeople(people, typed);

  function pick(name: string) {
    const done = completeMention(value, caret, name);
    onChange(done.text);
    setCaret(done.caret);
    // The browser puts the cursor at the end once the new text is there.
    requestAnimationFrame(() => {
      input.current?.focus();
      input.current?.setSelectionRange(done.caret, done.caret);
    });
  }

  return (
    <div>
      <Field
        label="Text"
        hint="Only staff can read this. Type @ and a name to tell a colleague."
        error={error}
      >
        {(control) => (
          <TextArea
            {...control}
            ref={input}
            required
            value={value}
            onChange={(event) => {
              onChange(event.target.value);
              setCaret(event.target.selectionStart);
            }}
            onSelect={(event) => setCaret(event.currentTarget.selectionStart)}
          />
        )}
      </Field>
      {offered.length > 0 && (
        <ul
          aria-label="Colleagues to mention"
          className="mt-2 flex flex-wrap gap-2"
        >
          {offered.map((person) => (
            <li key={person.id}>
              <button
                type="button"
                onClick={() => pick(person.full_name)}
                className="rounded-control bg-brand-soft text-brand-dark min-h-9 px-3 font-semibold"
              >
                {person.full_name}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
