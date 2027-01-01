//! Turning a draft into an invoice.

use domain::{
    access::Actor,
    change_log::{ChangeAction, Changes, EntityType},
    invoices::{InvoiceDetails, InvoiceKind, Numbering, Party, find_situation, line_taxes},
    places::Country,
    shared::{DomainError, add_days},
};
use sqlx::PgConnection;

use super::take_number;
use crate::{
    ServiceResult,
    sellers::load_seller,
    shared::{explain_constraint, record_change},
};

/// Gives a draft its number and date. From then on it cannot be changed.
///
/// Names, addresses and tax rates are taken as they are today, because a draft
/// can be older than a change to them. Everything is checked before the number
/// is taken, so a refused draft leaves no gap.
pub(crate) async fn issue_draft(
    conn: &mut PgConnection,
    actor: Option<&Actor>,
    draft: &InvoiceDetails,
) -> ServiceResult<()> {
    if draft.invoice.number.is_some() {
        return Err(DomainError::Conflict("This invoice was issued already.".to_owned()).into());
    }
    let id = draft.invoice.id;
    let seller = load_seller(conn, draft.seller_id).await?;
    let profile = db::billing_profiles::find(conn, draft.billing_profile_id)
        .await?
        .ok_or(DomainError::NotFound("The billing profile"))?;
    let countries = db::countries::list(conn).await?;
    let country = country_of(&countries, &seller.details.country_code)?;
    let buyer_country = country_of(&countries, &profile.country_code)?;
    let today = db::countries::today(conn, country).await?;

    if profile.address.is_none() {
        return Err(DomainError::Conflict(format!(
            "Add the address of {} to its billing profile. An invoice has to show it.",
            profile.legal_name
        ))
        .into());
    }
    let is_registered = seller.details.tax_number.is_some();
    let note = seller
        .details
        .zero_rated_note
        .as_deref()
        .filter(|_| draft.is_zero_rated && is_registered);
    if draft.is_zero_rated && is_registered && note.is_none() {
        return Err(DomainError::Conflict(format!(
            "Add the sentence for sales without tax to {} under Settings. The invoice has to show it.",
            seller.details.legal_name
        ))
        .into());
    }

    let situation = find_situation(&countries, &seller, &draft.place, draft.is_zero_rated)
        .ok_or_else(|| {
            DomainError::Conflict(
                "A state is missing. Delete this draft, fill in the state and create it again."
                    .to_owned(),
            )
        })?;
    let categories = db::tax_categories::list(conn).await?;
    for line in &draft.lines {
        let category = categories
            .iter()
            .find(|category| Some(category.id) == line.tax_category_id)
            .ok_or(DomainError::NotFound("The tax category"))?;
        let taxes = line_taxes(&seller, category, situation, today, line.net);
        if !taxes.is_empty() && category.service_code.is_none() {
            return Err(DomainError::Conflict(format!(
                "Add the service code of \"{}\" under Settings. An invoice with tax has to show it.",
                category.name
            ))
            .into());
        }
        db::invoice_lines::replace_taxes(conn, line.id, category.service_code.as_deref(), &taxes)
            .await?;
    }

    let numbering = Numbering {
        number: take_number(conn, &seller, country, InvoiceKind::Invoice, today).await?,
        issued_on: today,
        due_on: Some(add_days(today, i64::from(profile.rules.due_days))),
    };
    let parties = (
        &Party::from_seller(&seller, country),
        &Party::from_buyer(&profile, buyer_country),
    );
    db::invoices::issue(conn, id, &numbering, parties, note)
        .await
        .map_err(|error| {
            explain_constraint(
                error,
                "invoices_seller_id_number_key",
                DomainError::Conflict(format!(
                    "The number {} is in use. Choose another start for the numbers of {}.",
                    numbering.number, seller.details.legal_name
                )),
            )
        })?;
    let issued = db::invoices::find(conn, id, None)
        .await?
        .ok_or(DomainError::NotFound("The invoice"))?;
    record_change(
        conn,
        actor,
        (EntityType::Invoice, id),
        ChangeAction::Updated,
        Changes::between(Some(&draft.invoice), Some(&issued.invoice)),
    )
    .await
}

fn country_of<'a>(countries: &'a [Country], code: &str) -> Result<&'a Country, DomainError> {
    countries
        .iter()
        .find(|country| country.code == code)
        .ok_or(DomainError::NotFound("The country"))
}
