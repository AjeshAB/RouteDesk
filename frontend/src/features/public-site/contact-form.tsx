"use client";

import { Check, Send } from "lucide-react";
import Link from "next/link";
import { useState, type FormEvent } from "react";

import { Button } from "@/components/ui/button";
import { ErrorAlert } from "@/components/ui/error-alert";
import { SelectField } from "@/components/ui/select-field";
import { TextAreaField } from "@/components/ui/text-area-field";
import { TextField } from "@/components/ui/text-field";
import { ApiError } from "@/lib/api/api-error";
import type { SiteCount } from "@/lib/api/generated";

import { SITE_COUNT_OPTIONS } from "./site-count-options";
import { useSendContactRequest } from "./use-send-contact-request";

const EMPTY = {
  name: "",
  company: "",
  email: "",
  phone: "",
  siteCount: "" as SiteCount | "",
  message: "",
  website: "",
};

/** The contact form. What is sent becomes a ticket for the sales team. */
export function ContactForm() {
  const [form, setForm] = useState(EMPTY);
  const request = useSendContactRequest();
  const error = request.error ? ApiError.from(request.error) : null;

  function set<K extends keyof typeof EMPTY>(key: K) {
    return (value: (typeof EMPTY)[K]) =>
      setForm((current) => ({ ...current, [key]: value }));
  }

  function submit(event: FormEvent) {
    event.preventDefault();
    request.mutate({
      name: form.name,
      company: form.company || null,
      email: form.email,
      phone: form.phone || null,
      site_count: form.siteCount || null,
      message: form.message,
      website: form.website || null,
    });
  }

  if (request.isSuccess) {
    return (
      <div role="status" className="flex flex-col items-start gap-3 py-6">
        <span className="bg-good-soft text-good grid size-12 place-items-center rounded-[14px]">
          <Check size={24} aria-hidden />
        </span>
        <h2 className="text-2xl font-semibold">
          Thank you, your message reached us.
        </h2>
        <p className="text-ink-soft">
          We will answer by email at {form.email}.
        </p>
        <Button
          icon={Send}
          onClick={() => {
            setForm(EMPTY);
            request.reset();
          }}
        >
          Send another message
        </Button>
      </div>
    );
  }

  return (
    <form onSubmit={submit} className="flex flex-col gap-4">
      <ErrorAlert error={request.error} />
      <div className="grid gap-4 sm:grid-cols-2">
        <TextField
          label="Your name"
          autoComplete="name"
          required
          value={form.name}
          error={error?.fields.name}
          onChange={set("name")}
        />
        <TextField
          label="Company"
          autoComplete="organization"
          value={form.company}
          error={error?.fields.company}
          onChange={set("company")}
        />
        <TextField
          label="Work email"
          type="email"
          autoComplete="email"
          required
          value={form.email}
          error={error?.fields.email}
          onChange={set("email")}
        />
        <TextField
          label="Phone"
          hint="Optional"
          type="tel"
          autoComplete="tel"
          value={form.phone}
          error={error?.fields.phone}
          onChange={set("phone")}
        />
      </div>
      <SelectField
        label="How many sites?"
        emptyLabel="Choose a size"
        options={SITE_COUNT_OPTIONS}
        value={form.siteCount}
        onChange={(value) => set("siteCount")(value as SiteCount | "")}
      />
      <TextAreaField
        label="Message"
        required
        rows={5}
        hint="Which ISPs you work with, and what you would like RouteDesk to take off your hands."
        value={form.message}
        error={error?.fields.message}
        onChange={set("message")}
      />
      {/* Hidden from people and screen readers. Programs fill it in. */}
      <input
        type="text"
        name="website"
        tabIndex={-1}
        autoComplete="off"
        aria-hidden
        className="sr-only"
        value={form.website}
        onChange={(event) => set("website")(event.target.value)}
      />
      <div className="flex flex-wrap items-center justify-between gap-3">
        <span className="text-ink-muted max-w-sm text-sm">
          We use these details only to answer you. See the{" "}
          <Link href="/privacy" className="text-brand underline">
            privacy policy
          </Link>
          .
        </span>
        <Button
          icon={Send}
          type="submit"
          look="primary"
          isBusy={request.isPending}
        >
          Send message
        </Button>
      </div>
    </form>
  );
}
