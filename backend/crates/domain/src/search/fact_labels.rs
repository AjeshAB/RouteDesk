//! Names of the facts that a match can be explained with.

/// What the facts in the queries of `db::search` are called on screen. Optional
/// details are not here, because they bring their own names.
const LABELS: &[(&str, &str)] = &[
    ("address", "Address"),
    ("amount", "Amount"),
    ("available", "Available"),
    ("bill_number", "Bill number"),
    ("billed_to", "Billed to"),
    ("circuit_id", "Circuit ID"),
    ("connection_type", "Connection"),
    ("description", "Description"),
    ("email", "Email"),
    ("emails", "Emailed to"),
    ("invoice_emails", "Invoice emails"),
    ("job_title", "Job title"),
    ("message", "Message"),
    ("note", "Note"),
    ("payment_references", "Payment reference"),
    ("paid_to", "Paid to"),
    ("people", "People"),
    ("phone", "Phone"),
    ("postal_code", "Postal code"),
    ("product", "Product"),
    ("purpose", "For"),
    ("reason", "Reason"),
    ("reference", "Reference"),
    ("roles", "Roles"),
    ("state", "State"),
    ("tags", "Tags"),
    ("tax_number", "Tax number"),
    ("type", "Type"),
    ("username", "User name"),
    ("whatsapp", "WhatsApp"),
];

/// Finds the name of a fact.
pub(super) fn fact_label(key: &str) -> Option<&'static str> {
    LABELS
        .iter()
        .find(|(known, _)| *known == key)
        .map(|(_, label)| *label)
}
