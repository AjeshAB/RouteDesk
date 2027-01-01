//! Helpers for the services of sellers.

use domain::{
    sellers::{Seller, SellerInput},
    shared::DomainError,
};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::ServiceResult;

/// Loads a seller.
pub(crate) async fn load_seller(conn: &mut PgConnection, id: Uuid) -> ServiceResult<Seller> {
    let found = db::sellers::find(conn, id).await?;
    Ok(found.ok_or(DomainError::NotFound("The company"))?)
}

/// Cleans and checks input, including the format of the tax number. Keeps exactly
/// one default: the first seller, until another one takes over.
pub(super) async fn check_input(
    conn: &mut PgConnection,
    id: Uuid,
    input: SellerInput,
) -> ServiceResult<SellerInput> {
    let country = db::countries::find(conn, &input.country_code).await?;
    let mut input = input.checked(country.as_ref())?;
    if let (Some(country), Some(number)) = (&country, &input.tax_number)
        && !db::countries::tax_number_fits(conn, country, number).await?
    {
        return Err(DomainError::field(
            "tax_number",
            format!("This is not a valid {}.", country.tax_number_label),
        )
        .into());
    }
    let has_other = db::sellers::list(conn)
        .await?
        .iter()
        .any(|seller| seller.id != id && seller.details.is_default);
    if !has_other {
        input.is_default = true;
    } else if input.is_default {
        db::sellers::clear_default(conn).await?;
    }
    Ok(input)
}
