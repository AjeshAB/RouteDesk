//! What day it is for our own company.

use chrono::{Datelike, NaiveDate};
use sqlx::PgConnection;

use crate::ServiceResult;

/// Today, as our default company counts it.
pub(crate) struct CompanyDay {
    /// Today's date.
    pub today: NaiveDate,
    /// First month of the financial year, from 1 to 12.
    fiscal_year_start_month: u32,
}

impl CompanyDay {
    /// First day of the financial year that today is in.
    pub fn year_start(&self) -> NaiveDate {
        let month = self.fiscal_year_start_month;
        let year = self.today.year() - i32::from(self.today.month() < month);
        NaiveDate::from_ymd_opt(year, month, 1).unwrap_or(self.today)
    }
}

/// Finds out what day it is where our default company is. Before one is entered
/// nothing depends on it yet, so any country will do.
pub(crate) async fn company_day(conn: &mut PgConnection) -> ServiceResult<CompanyDay> {
    let sellers = db::sellers::list(conn).await?;
    let countries = db::countries::list(conn).await?;
    let home = sellers
        .iter()
        .find(|seller| seller.details.is_default)
        .map(|seller| &seller.details.country_code);
    let country = countries
        .iter()
        .find(|country| Some(&country.code) == home)
        .or(countries.first());
    Ok(match country {
        Some(country) => CompanyDay {
            today: db::countries::today(conn, country).await?,
            fiscal_year_start_month: country.fiscal_year_start_month,
        },
        None => CompanyDay {
            today: chrono::Utc::now().date_naive(),
            fiscal_year_start_month: 1,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_financial_year_starts_in_its_month() {
        let start = |today: &str| {
            CompanyDay {
                today: today.parse().unwrap(),
                fiscal_year_start_month: 4,
            }
            .year_start()
            .to_string()
        };
        assert_eq!(start("2027-01-01"), "2026-04-01");
        assert_eq!(start("2027-04-01"), "2027-04-01");
    }
}
