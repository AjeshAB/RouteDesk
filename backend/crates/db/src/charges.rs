//! The `charges` table.

use std::collections::HashMap;

use chrono::NaiveDate;
use domain::{
    charges::{
        BillableCharge, BillableLink, BillableSite, Charge, ChargeInput, ChargeOwner,
        ChargeOwnerKind, ChargeSide, Cycle,
    },
    tax::PlaceOfSupply,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::stored::parse_stored;

/// A `charges` row with the names of what it refers to.
struct ChargeRow {
    id: Uuid,
    project_id: Option<Uuid>,
    location_id: Option<Uuid>,
    link_id: Option<Uuid>,
    side: String,
    type_id: Uuid,
    type_name: String,
    tax_category_id: Option<Uuid>,
    tax_category_name: Option<String>,
    description: Option<String>,
    currency: String,
    amount: i64,
    quantity: i32,
    discount_bp: i32,
    unit: String,
    price_every: i32,
    bill_every: i32,
    timing: String,
    starts_on: NaiveDate,
    ends_on: Option<NaiveDate>,
    billed_until: Option<NaiveDate>,
}

impl TryFrom<ChargeRow> for Charge {
    type Error = sqlx::Error;

    fn try_from(row: ChargeRow) -> Result<Self, Self::Error> {
        let owner = [
            (ChargeOwnerKind::Project, row.project_id),
            (ChargeOwnerKind::Location, row.location_id),
            (ChargeOwnerKind::Link, row.link_id),
        ]
        .into_iter()
        .find_map(|(kind, id)| id.map(|id| ChargeOwner { kind, id }))
        .ok_or_else(|| sqlx::Error::Decode("a charge without an owner".into()))?;
        Ok(Self {
            id: row.id,
            owner,
            type_name: row.type_name,
            tax_category_name: row.tax_category_name,
            billed_until: row.billed_until,
            details: ChargeInput {
                side: parse_stored(&row.side)?,
                type_id: row.type_id,
                tax_category_id: row.tax_category_id,
                description: row.description,
                currency: row.currency,
                amount: row.amount,
                quantity: row.quantity,
                discount_bp: row.discount_bp,
                cycle: Cycle {
                    unit: parse_stored(&row.unit)?,
                    price_every: row.price_every,
                    bill_every: row.bill_every,
                    timing: parse_stored(&row.timing)?,
                },
                starts_on: row.starts_on,
                ends_on: row.ends_on,
            },
        })
    }
}

/// Lists the charges of a project, location or link, oldest first.
pub async fn list(conn: &mut PgConnection, owner: ChargeOwner) -> sqlx::Result<Vec<Charge>> {
    select(conn, None, Some(owner), None, None).await
}

/// Loads one charge.
pub async fn find(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<Option<Charge>> {
    Ok(select(conn, Some(&[id]), None, None, None).await?.pop())
}

/// Loads what ISPs cost, or only the costs with these ids.
pub(crate) async fn list_costs(
    conn: &mut PgConnection,
    ids: Option<&[Uuid]>,
) -> sqlx::Result<Vec<Charge>> {
    select(conn, ids, None, None, Some(ChargeSide::Isp)).await
}

/// Loads charges by their ids, those of one owner, everything that the customer of
/// a project pays for, or one side.
async fn select(
    conn: &mut PgConnection,
    ids: Option<&[Uuid]>,
    owner: Option<ChargeOwner>,
    billed_project_id: Option<Uuid>,
    side: Option<ChargeSide>,
) -> sqlx::Result<Vec<Charge>> {
    let owner_id = |kind| owner.and_then(|owner| owner.id_if(kind));
    sqlx::query_as!(
        ChargeRow,
        r#"SELECT charges.id, charges.project_id, charges.location_id, charges.link_id,
                  charges.side, charges.type_id, types.label AS type_name,
                  charges.tax_category_id, tax_categories.name AS "tax_category_name?",
                  charges.description, charges.currency, charges.amount, charges.quantity,
                  charges.discount_bp, charges.unit, charges.price_every, charges.bill_every,
                  charges.timing, charges.starts_on, charges.ends_on,
                  greatest(
                      (SELECT max(period_end) FROM invoice_lines
                       WHERE charge_id = charges.id AND holds_period),
                      (SELECT max(period_end) FROM isp_payment_lines
                       WHERE charge_id = charges.id AND holds_period)) AS billed_until
           FROM charges
           JOIN list_options AS types ON types.id = charges.type_id
           LEFT JOIN tax_categories ON tax_categories.id = charges.tax_category_id
           LEFT JOIN links ON links.id = charges.link_id
           LEFT JOIN locations ON locations.id = coalesce(charges.location_id, links.location_id)
           WHERE ($1::uuid[] IS NULL OR charges.id = ANY ($1))
             AND ($2::uuid IS NULL OR charges.project_id = $2)
             AND ($3::uuid IS NULL OR charges.location_id = $3)
             AND ($4::uuid IS NULL OR charges.link_id = $4)
             AND ($5::uuid IS NULL OR (charges.side = 'customer'
                  AND $5 = coalesce(charges.project_id, locations.project_id)))
             AND ($6::text IS NULL OR charges.side = $6)
           ORDER BY charges.created_at, charges.id"#,
        ids,
        owner_id(ChargeOwnerKind::Project),
        owner_id(ChargeOwnerKind::Location),
        owner_id(ChargeOwnerKind::Link),
        billed_project_id,
        side.map(ChargeSide::as_str)
    )
    .fetch_all(conn)
    .await?
    .into_iter()
    .map(Charge::try_from)
    .collect()
}

/// Loads what the customer of a project pays for, with all that decides how it is
/// invoiced. Sorted by location and link, the order of the lines on an invoice.
pub async fn list_billable(
    conn: &mut PgConnection,
    project_id: Uuid,
) -> sqlx::Result<Vec<BillableCharge>> {
    let charges = select(&mut *conn, None, None, Some(project_id), None).await?;
    let places = sqlx::query!(
        r#"SELECT charges.id,
                  coalesce(locations.billing_profile_id, defaults.id) AS billing_profile_id,
                  locations.id AS "location_id?", locations.name AS "location_name?",
                  locations.country_code AS "country_code?", locations.region_code,
                  links.id AS "link_id?", concat_ws(' ', isps.name, links.code) AS "link_name!",
                  links.live_on, links.terminated_on
           FROM charges
           LEFT JOIN links ON links.id = charges.link_id
           LEFT JOIN isps ON isps.id = links.isp_id
           LEFT JOIN locations ON locations.id = coalesce(charges.location_id, links.location_id)
           LEFT JOIN billing_profiles AS defaults
                  ON defaults.project_id = $1 AND defaults.is_default
           WHERE charges.side = 'customer'
             AND coalesce(charges.project_id, locations.project_id) = $1
           ORDER BY lower(locations.name) NULLS FIRST, locations.id, links.code NULLS FIRST,
                    charges.created_at, charges.id"#,
        project_id
    )
    .fetch_all(&mut *conn)
    .await?;
    let held = sqlx::query!(
        r#"SELECT charge_id AS "charge_id!", period_start, period_end
           FROM invoice_lines
           JOIN invoices ON invoices.id = invoice_lines.invoice_id
           WHERE invoices.project_id = $1 AND holds_period AND charge_id IS NOT NULL
           ORDER BY period_start"#,
        project_id
    )
    .fetch_all(conn)
    .await?;

    let mut charges: HashMap<Uuid, Charge> = charges
        .into_iter()
        .map(|charge| (charge.id, charge))
        .collect();
    let mut taken: HashMap<Uuid, Vec<(NaiveDate, NaiveDate)>> = HashMap::new();
    for row in held {
        taken
            .entry(row.charge_id)
            .or_default()
            .push((row.period_start, row.period_end));
    }
    Ok(places
        .into_iter()
        .filter_map(|row| {
            let site = match (row.location_id, row.location_name, row.country_code) {
                (Some(id), Some(name), Some(country)) => Some(BillableSite {
                    id,
                    name,
                    place: PlaceOfSupply {
                        country,
                        region: row.region_code,
                    },
                }),
                _ => None,
            };
            Some(BillableCharge {
                charge: charges.remove(&row.id)?,
                billing_profile_id: row.billing_profile_id,
                site,
                link: row.link_id.map(|id| BillableLink {
                    id,
                    name: row.link_name,
                    live_on: row.live_on,
                    terminated_on: row.terminated_on,
                }),
                taken: taken.remove(&row.id).unwrap_or_default(),
            })
        })
        .collect())
}

/// Lists the projects whose customers pay for something.
pub async fn list_billed_projects(conn: &mut PgConnection) -> sqlx::Result<Vec<Uuid>> {
    sqlx::query_scalar!(
        r#"SELECT DISTINCT coalesce(charges.project_id, locations.project_id) AS "id!"
           FROM charges
           LEFT JOIN links ON links.id = charges.link_id
           LEFT JOIN locations ON locations.id = coalesce(charges.location_id, links.location_id)
           WHERE charges.side = $1"#,
        ChargeSide::Customer.as_str()
    )
    .fetch_all(conn)
    .await
}

/// Stores a new charge.
pub async fn insert(
    conn: &mut PgConnection,
    id: Uuid,
    owner: ChargeOwner,
    input: &ChargeInput,
) -> sqlx::Result<()> {
    sqlx::query!(
        "INSERT INTO charges
             (id, project_id, location_id, link_id, side, type_id, tax_category_id, description,
              currency, amount, quantity, discount_bp, unit, price_every, bill_every, timing,
              starts_on, ends_on)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15, $16, $17, $18)",
        id,
        owner.id_if(ChargeOwnerKind::Project),
        owner.id_if(ChargeOwnerKind::Location),
        owner.id_if(ChargeOwnerKind::Link),
        input.side.as_str(),
        input.type_id,
        input.tax_category_id,
        input.description,
        input.currency,
        input.amount,
        input.quantity,
        input.discount_bp,
        input.cycle.unit.as_str(),
        input.cycle.price_every,
        input.cycle.bill_every,
        input.cycle.timing.as_str(),
        input.starts_on,
        input.ends_on
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Stores a changed charge. Who pays it stays.
pub async fn update(conn: &mut PgConnection, id: Uuid, input: &ChargeInput) -> sqlx::Result<()> {
    sqlx::query!(
        "UPDATE charges
         SET type_id = $2, tax_category_id = $3, description = $4, currency = $5, amount = $6,
             quantity = $7, discount_bp = $8, unit = $9, price_every = $10, bill_every = $11,
             timing = $12, starts_on = $13, ends_on = $14
         WHERE id = $1",
        id,
        input.type_id,
        input.tax_category_id,
        input.description,
        input.currency,
        input.amount,
        input.quantity,
        input.discount_bp,
        input.cycle.unit.as_str(),
        input.cycle.price_every,
        input.cycle.bill_every,
        input.cycle.timing.as_str(),
        input.starts_on,
        input.ends_on
    )
    .execute(conn)
    .await?;
    Ok(())
}

/// Removes a charge. Fails if it is on an invoice or a payment.
pub async fn delete(conn: &mut PgConnection, id: Uuid) -> sqlx::Result<()> {
    sqlx::query!("DELETE FROM charges WHERE id = $1", id)
        .execute(conn)
        .await?;
    Ok(())
}
